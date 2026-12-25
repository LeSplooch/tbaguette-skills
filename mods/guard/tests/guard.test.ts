import { expect, test } from 'claude-code/testing'
import type { On } from 'claude-code'

const PERSON = { kind: 'composer' } as const
const MODEL_ORIGIN = { kind: 'plugin' } as const
const PRESENTATION = { isFullscreen: false, columns: 100 }

function engine(on: On, existingPaths: string[] = []) {
  const existing = new Set(existingPaths)
  const executed: string[] = []
  const statuses: (string | undefined)[] = []
  on('command.register', () => ({ value: { command: 'guard' } }))
  on('session.start', (_, e) => ({ cwd: e.cwd }))
  on('session.cwd', () => ({ value: '/work' }))
  on('session.surfaces', () => ({ value: ['terminal'] }))
  on('fs.stat', (_, e) => {
    if (existing.has(e.path)) return { value: { size: 42, mtimeMs: 1, realPath: e.path } }
    throw new Error(`ENOENT: ${e.path}`)
  })
  on('tool.call', (_, e) => {
    executed.push(String(e.tool))
    return { result: 'ok' }
  })
  on('ui.status', (_, e) => {
    statuses.push(e.text)
    return { value: undefined }
  })
  on('ui.toast', () => ({ value: undefined }))
  return { executed, statuses }
}

async function start($: any) {
  await $.session.start({ cwd: '/work', surface: 'terminal', isInteractive: true })
}

async function cmd($: any, args: string, origin: object = PERSON) {
  return $.command.run({ command: 'guard', args, origin, presentation: PRESENTATION })
}

test('blocks git --no-verify, -n, core.hooksPath, and HUSKY=0 without leaking bypass hints', async ($, on) => {
  engine(on)
  await start($)
  for (const command of [
    'git commit -m "wip" --no-verify',
    'git commit -nm "wip"',
    'git push --no-verify origin main',
    'git -c core.hooksPath=/dev/null commit -m "x"',
    'git config core.hooksPath /tmp/empty',
    'HUSKY=0 git commit -m "x"',
  ]) {
    const res = await $.tool.call({ tool: 'Bash', command })
    expect(res.deny).toBeDefined()
    expect(res.deny).not.toContain('/guard')
    expect(res.deny).not.toContain('allow-once')
    expect(res.deny).not.toContain('unlock')
  }
})

test('does not false-positive on heredoc text or commit messages mentioning --no-verify', async ($, on) => {
  const env = engine(on)
  await start($)
  const r1 = await $.tool.call({
    tool: 'Bash',
    command: 'cat <<EOF > notes.md\nNever run git commit --no-verify or rm -rf /\nEOF',
  })
  expect(r1.deny).toBeUndefined()
  const r2 = await $.tool.call({
    tool: 'Bash',
    command: 'git commit -m "document why --no-verify is blocked"',
  })
  expect(r2.deny).toBeUndefined()
  const r3 = await $.tool.call({
    tool: 'Bash',
    command: 'git commit -mn "message is literally n"',
  })
  expect(r3.deny).toBeUndefined()
  expect(env.executed.length).toBe(3)
})

test('protects existing linter and typecheck configs across Edit/Write/MultiEdit/NotebookEdit and Bash', async ($, on) => {
  engine(on, ['/work/eslint.config.js', '/work/tsconfig.json', '/work/ruff.toml'])
  await start($)

  for (const tool of ['Edit', 'Write', 'MultiEdit']) {
    const blocked = await $.tool.call({ tool, file_path: 'eslint.config.js' })
    expect(blocked.deny).toBeDefined()
    expect(blocked.deny).not.toContain('/guard')
  }
  const nb = await $.tool.call({ tool: 'NotebookEdit', notebook_path: 'tsconfig.json' })
  expect(nb.deny).toBeDefined()

  const sedBlocked = await $.tool.call({ tool: 'Bash', command: "sed -i 's/error/off/' ruff.toml" })
  expect(sedBlocked.deny).toBeDefined()
  const redirBlocked = await $.tool.call({ tool: 'Bash', command: 'echo "{}" > tsconfig.json' })
  expect(redirBlocked.deny).toBeDefined()

  // Creating a brand-new config that does not exist yet is allowed.
  const newConfig = await $.tool.call({ tool: 'Write', file_path: 'biome.json' })
  expect(newConfig.deny).toBeUndefined()
})

test('human-only unlock and allow-once work; non-human origins are refused', async ($, on) => {
  engine(on, ['/work/tsconfig.json'])
  await start($)

  const deniedOrigin = await cmd($, 'allow-once', MODEL_ORIGIN)
  expect(deniedOrigin.text).toContain('only the person')
  expect((await $.tool.call({ tool: 'Edit', file_path: 'tsconfig.json' })).deny).toBeDefined()

  await cmd($, 'allow-once', PERSON)
  expect((await $.tool.call({ tool: 'Edit', file_path: 'tsconfig.json' })).deny).toBeUndefined()
  // Second edit is blocked again after one-shot token is spent.
  expect((await $.tool.call({ tool: 'Edit', file_path: 'tsconfig.json' })).deny).toBeDefined()

  await cmd($, 'unlock tsconfig.json', PERSON)
  expect((await $.tool.call({ tool: 'Edit', file_path: 'tsconfig.json' })).deny).toBeUndefined()
  await cmd($, 'lock tsconfig.json', PERSON)
  expect((await $.tool.call({ tool: 'Edit', file_path: 'tsconfig.json' })).deny).toBeDefined()
})

test('opt-in destructive hard block stays off by default and blocks catastrophic ops when enabled', async ($, on) => {
  engine(on)
  await start($)

  expect((await $.tool.call({ tool: 'Bash', command: 'git reset --hard HEAD~1' })).deny).toBeUndefined()

  await cmd($, 'destructive on', PERSON)
  for (const command of [
    'rm -rf /',
    'rm -rf .',
    'git reset --hard HEAD~1',
    'git clean -fd',
    'git push --force origin master',
    'psql -c "DROP TABLE users;"',
  ]) {
    const res = await $.tool.call({ tool: 'Bash', command })
    expect(res.deny).toBeDefined()
    expect(res.deny).not.toContain('/guard')
  }
  expect((await $.tool.call({ tool: 'Bash', command: 'git push --force-with-lease origin feature' })).deny).toBeUndefined()
  expect((await $.tool.call({ tool: 'Bash', command: 'cat <<EOF\ngit reset --hard\nEOF' })).deny).toBeUndefined()
  // Plus-prefixed refspec and --force combined with --force-with-lease must still be blocked on main/master.
  expect((await $.tool.call({ tool: 'Bash', command: 'git push origin +HEAD:main' })).deny).toBeDefined()
  expect((await $.tool.call({ tool: 'Bash', command: 'git push --force --force-with-lease origin main' })).deny).toBeDefined()
})

test('defeats adversarial shell bypasses (# <<X poisoning, $() in quotes, wrappers, cd, no-space redirect, symlinks, case)', async ($, on) => {
  on('command.register', () => ({ value: { command: 'guard' } }))
  on('session.start', (_, e) => ({ cwd: e.cwd }))
  on('session.cwd', () => ({ value: '/work' }))
  on('session.surfaces', () => ({ value: ['terminal'] }))
  on('fs.stat', (_, e) => {
    if (e.path === '/work/safe-link.json') return { value: { size: 42, mtimeMs: 1, realPath: '/work/tsconfig.json' } }
    if (e.path === '/work/tsconfig.json' || e.path === '/work/TSCONFIG.JSON' || e.path === '/work/sub/tsconfig.json') {
      return { value: { size: 42, mtimeMs: 1, realPath: e.path } }
    }
    throw new Error(`ENOENT: ${e.path}`)
  })
  on('tool.call', () => ({ result: 'ok' }))
  on('ui.status', () => ({ value: undefined }))
  on('ui.toast', () => ({ value: undefined }))
  await start($)

  for (const command of [
    '# <<X\ngit commit -m "wip" --no-verify',
    ': "$(git commit -m wip --no-verify)"',
    'export HUSKY=0; git commit -m wip',
    'git --config-env=core.hooksPath=X commit -m wip',
    "GIT_CONFIG_PARAMETERS=\"'core.hooksPath=/dev/null'\" git commit -m wip",
    'sudo -u root git commit --no-verify',
    'nice -n 10 git commit --no-verify',
    "bash -c 'git commit --no-verify'",
    "echo '{}'>tsconfig.json",
    "cd sub && echo '{}' > tsconfig.json",
  ]) {
    const res = await $.tool.call({ tool: 'Bash', command })
    expect(res.deny, command).toBeDefined()
  }

  // Symlinked Edit path and uppercase config spelling are both blocked.
  expect((await $.tool.call({ tool: 'Edit', file_path: 'safe-link.json' })).deny).toBeDefined()
  expect((await $.tool.call({ tool: 'Edit', file_path: 'TSCONFIG.JSON' })).deny).toBeDefined()
})
