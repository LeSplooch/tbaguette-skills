import { expect, mock, test } from 'claude-code/testing'
import type { On } from 'claude-code'

const PERSON = { kind: 'composer' } as const
const MODEL_ORIGIN = { kind: 'plugin' } as const
const PRESENTATION = { isFullscreen: false, columns: 100 }

function engine(on: On, opts: { files?: string[]; exitCodes?: number[]; stdout?: string; stderr?: string } = {}) {
  const existing = new Set(opts.files ?? ['/work/Cargo.toml'])
  const queue = [...(opts.exitCodes ?? [0])]
  const runs: string[][] = []
  const toasts: string[] = []
  mock.clock(on, { now: 1_000_000 })
  on('command.register', () => ({ value: { command: 'check' } }))
  on('session.start', (_, e) => ({ cwd: e.cwd }))
  on('session.cwd', () => ({ value: '/work' }))
  on('session.surfaces', () => ({ value: ['terminal'] }))
  on('fs.stat', (_, e) => {
    if (existing.has(e.path)) return { value: { size: 10, mtimeMs: 1, realPath: e.path } }
    throw new Error(`ENOENT: ${e.path}`)
  })
  on('process.run', (_, e) => {
    runs.push([...e.argv])
    const exitCode = queue.length > 1 ? queue.shift()! : queue[0]!
    return { value: { exitCode, stdout: opts.stdout ?? '', stderr: opts.stderr ?? '' } }
  })
  on('tool.call', () => ({ result: 'ok' }))
  on('prompt.submit', (_, e) => ({ text: e.text }))
  on('classic.Stop', () => ({}))
  on('ui.status', () => ({ value: undefined }))
  on('ui.toast', (_, e) => {
    toasts.push(e.text)
    return { value: undefined }
  })
  return { runs, toasts }
}

async function start($: any) {
  await $.session.start({ cwd: '/work', surface: 'terminal', isInteractive: true })
}

test('runs detected cargo check once at Stop after Rust edit and passes cleanly', async ($, on) => {
  const env = engine(on, { files: ['/work/Cargo.toml'], exitCodes: [0] })
  await start($)
  await $.tool.call({ tool: 'Edit', file_path: 'src/lib.rs' })
  const stop = await $.classic.Stop({})
  expect(stop.block).toBeUndefined()
  expect(env.runs.length).toBe(1)
  expect(env.runs[0]).toEqual(['cargo', 'check', '--quiet'])
})

test('blocks Stop once on failure, then allows Stop on second consecutive failure (single-retry guard)', async ($, on) => {
  const env = engine(on, {
    files: ['/work/tsconfig.json', '/work/node_modules/.bin/tsc'],
    exitCodes: [1, 1],
    stderr: 'src/app.ts(10,3): error TS2322',
  })
  await start($)
  await $.tool.call({ tool: 'Edit', file_path: 'src/app.ts' })

  const firstStop = await $.classic.Stop({})
  expect(firstStop.block).toContain('TS2322')
  expect(env.runs[0]).toEqual(['/work/node_modules/.bin/tsc', '--noEmit'])

  const secondStop = await $.classic.Stop({ stop_hook_active: true })
  expect(secondStop.block).toBeUndefined()
  expect(env.toasts.some(t => t.includes('single retry'))).toBe(true)
})

test('skips vendor, node_modules, and target edits without spawning check', async ($, on) => {
  const env = engine(on, { files: ['/work/Cargo.toml'], exitCodes: [1] })
  await start($)
  await $.tool.call({ tool: 'Write', file_path: 'target/debug/out.rs' })
  await $.tool.call({ tool: 'Write', file_path: 'node_modules/pkg/index.ts' })
  const stop = await $.classic.Stop({})
  expect(stop.block).toBeUndefined()
  expect(env.runs.length).toBe(0)
})

test('human-only /check set overrides command and non-human origins are refused', async ($, on) => {
  const env = engine(on, { files: [], exitCodes: [0] })
  await start($)
  const denied = await $.command.run({ command: 'check', args: 'set echo hi', origin: MODEL_ORIGIN, presentation: PRESENTATION })
  expect(denied.text).toContain('only the person')

  const ok = await $.command.run({ command: 'check', args: 'set go test ./...', origin: PERSON, presentation: PRESENTATION })
  expect(ok.text).toContain('go test ./...')
  await $.tool.call({ tool: 'Edit', file_path: 'main.go' })
  await $.classic.Stop({})
  expect(env.runs[0]).toEqual(['sh', '-c', 'go test ./...'])
})

test('runs all touched languages in polyglot monorepo turns, skips missing tools, and clears stale dirtyFiles after retry cap', async ($, on) => {
  const env = engine(on, {
    files: ['/work/site/Cargo.toml', '/work/web/tsconfig.json'],
    exitCodes: [0, 1, 1],
    stderr: 'web/app.ts(2,1): error TS1005',
  })
  await start($)
  await $.tool.call({ tool: 'Edit', file_path: 'site/src/lib.rs' })
  await $.tool.call({ tool: 'Edit', file_path: 'web/app.ts' })

  const stop1 = await $.classic.Stop({})
  expect(stop1.block).toContain('TS1005')
  expect(env.runs.length).toBe(2)

  // Second failure stops and clears dirtyFiles so next unrelated read-only turn does not re-trigger.
  const stop2 = await $.classic.Stop({ stop_hook_active: true })
  expect(stop2.block).toBeUndefined()
  await $.prompt.submit({ text: 'explain this function', origin: PERSON })
  const stop3 = await $.classic.Stop({})
  expect(stop3.block).toBeUndefined()
  expect(env.runs.length).toBe(4) // 2 on stop1 + 2 on stop2, 0 on stop3
})
