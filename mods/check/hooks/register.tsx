import { atom, read, update } from 'claude-code'
import type { EngineInterface, PromptOrigin, Register } from 'claude-code'

import type { CheckState } from '../types'

const SHAPE = 'check-1'
const INITIAL: CheckState = {
  isOn: true,
  customCommand: null,
  dirtyFiles: [],
  retriedThisCycle: false,
  lastResult: null,
}

const state = atom({ plugin: 'check', key: 'state' } as const, INITIAL, { shape: SHAPE })

const WRITE_TOOLS = new Set(['Edit', 'Write', 'MultiEdit', 'NotebookEdit'])
const CHECK_TIMEOUT_MS = 120_000
const SKIP_DIR_RE = /(?:^|\/)(?:node_modules|target|\.git|vendor|dist|build|\.venv|__pycache__|\.next|\.cache)(?:\/|$)/

const USAGE = [
  'Usage:',
  '  /check              show active check command, pending edited files, and last result',
  '  /check now          run the detected or configured check command immediately',
  '  /check set <cmd>    override auto-detection with an explicit shell command',
  '  /check clear        clear the custom command and return to auto-detection',
  '  /check off | on     pause or resume automatic Stop checks for this session',
].join('\n')

export function shouldTrackPath(path: string): boolean {
  const clean = path.replace(/\\/g, '/')
  return clean !== '' && !SKIP_DIR_RE.test(clean)
}

export type DetectedCheck = { label: string; cwd: string; argv: string[] }

async function fileExists($: EngineInterface, path: string): Promise<boolean> {
  try {
    await $.fs.stat(path)
    return true
  } catch {
    return false
  }
}

function normalizeJoin(cwd: string, relOrAbs: string): string {
  const raw = relOrAbs.replace(/\\/g, '/')
  const full = raw.startsWith('/') ? raw : `${cwd.replace(/\/$/, '')}/${raw}`
  const parts: string[] = []
  for (const p of full.split('/')) {
    if (p === '' || p === '.') continue
    if (p === '..') parts.pop()
    else parts.push(p)
  }
  return `/${parts.join('/')}`
}

function dirname(p: string): string {
  const cut = p.lastIndexOf('/')
  return cut <= 0 ? '/' : p.slice(0, cut)
}

/** Walks up from `filePath`'s parent directory to `root` looking for the nearest manifest file. */
async function findNearestManifest($: EngineInterface, root: string, filePath: string, names: readonly string[]): Promise<string | null> {
  const normRoot = root.replace(/\/$/, '') || '/'
  let dir = dirname(normalizeJoin(normRoot, filePath))
  for (let steps = 0; steps < 12; steps++) {
    for (const name of names) {
      if (await fileExists($, `${dir === '/' ? '' : dir}/${name}`)) return dir
    }
    if (dir === normRoot || dir === '/') break
    const parent = dirname(dir)
    if (parent === dir) break
    dir = parent
  }
  return null
}

/**
 * Polyglot + monorepo-aware detector: finds every applicable fast compile/lint/typecheck
 * command for the edited files (walking upward from each edited file to `cwd`).
 */
export async function detectChecks($: EngineInterface, cwd: string, files: readonly string[]): Promise<DetectedCheck[]> {
  const root = cwd.replace(/\/$/, '') || '/'
  const checks: DetectedCheck[] = []
  const seen = new Set<string>()
  const add = (label: string, dir: string, argv: string[]) => {
    const key = `${dir}|${label}`
    if (!seen.has(key)) {
      seen.add(key)
      checks.push({ label, cwd: dir, argv })
    }
  }

  const probeList = files.length > 0 ? files : ['']
  for (const f of probeList) {
    const ext = f.includes('.') ? f.slice(f.lastIndexOf('.')).toLowerCase() : ''
    const checkAll = ext === ''
    const probeFile = f === '' ? `${root}/placeholder` : f

    if (ext === '.rs' || checkAll) {
      const dir = await findNearestManifest($, root, probeFile, ['Cargo.toml'])
      if (dir !== null) add('cargo check', dir, ['cargo', 'check', '--quiet'])
    }
    if (ext === '.ts' || ext === '.tsx' || ext === '.mts' || ext === '.cts' || checkAll) {
      const dir = await findNearestManifest($, root, probeFile, ['tsconfig.json'])
      if (dir !== null) {
        const localTsc = `${dir}/node_modules/.bin/tsc`
        const bin = (await fileExists($, localTsc)) ? localTsc : 'tsc'
        add('tsc --noEmit', dir, [bin, '--noEmit'])
      }
    }
    if (ext === '.js' || ext === '.jsx' || ext === '.ts' || ext === '.tsx' || checkAll) {
      const dir = await findNearestManifest($, root, probeFile, ['biome.json', 'biome.jsonc'])
      if (dir !== null) {
        const localBiome = `${dir}/node_modules/.bin/biome`
        const bin = (await fileExists($, localBiome)) ? localBiome : 'biome'
        add('biome check', dir, [bin, 'check', '.'])
      }
    }
    if (ext === '.py' || checkAll) {
      const dir = await findNearestManifest($, root, probeFile, ['ruff.toml', '.ruff.toml', 'pyproject.toml'])
      if (dir !== null) add('ruff check', dir, ['ruff', 'check', '.'])
    }
    if (ext === '.go' || checkAll) {
      const dir = await findNearestManifest($, root, probeFile, ['go.mod'])
      if (dir !== null) add('go vet', dir, ['go', 'vet', './...'])
    }
  }
  return checks
}

/** Back-compat helper returning the first detected check. */
export async function detectCheck($: EngineInterface, cwd: string, files: readonly string[]): Promise<DetectedCheck | null> {
  return (await detectChecks($, cwd, files))[0] ?? null
}

function summarizeOutput(stdout: string, stderr: string): string {
  const combined = `${stdout}\n${stderr}`.trim()
  if (combined === '') return '(no output)'
  return combined.split('\n').slice(-20).join('\n').slice(-1800)
}

function isMissingBinaryError(err: unknown, exitCode?: number): boolean {
  if (exitCode === 127) return true
  const msg = String(err)
  return /\bENOENT\b|not found|No such file/i.test(msg)
}

async function isPerson($: EngineInterface, origin: Pick<PromptOrigin, 'kind'>): Promise<boolean> {
  if (origin.kind === 'composer' || origin.kind === 'bridge') return true
  return origin.kind === 'sdk' && (await $.session.surfaces()).length > 0
}

function showStatus($: EngineInterface, s: CheckState) {
  if (!s.isOn) {
    $.ui.status('check off')
    return
  }
  if (s.lastResult === null) {
    $.ui.status(s.dirtyFiles.length > 0 ? `check (${s.dirtyFiles.length} edited)` : undefined)
    return
  }
  $.ui.status(s.lastResult.exitCode === 0 ? 'check ok' : `check fail (${s.lastResult.exitCode})`)
}

type RunOutcome = { command: string; exitCode: number; summary: string; missingTools: string[] }

async function runChecks($: EngineInterface, cwd: string, s: CheckState): Promise<RunOutcome | null> {
  const specs: DetectedCheck[] = s.customCommand !== null
    ? [{ label: s.customCommand, cwd, argv: ['sh', '-c', s.customCommand] }]
    : await detectChecks($, cwd, s.dirtyFiles)
  if (specs.length === 0) return null

  const failures: string[] = []
  const missingTools: string[] = []
  const ranLabels: string[] = []
  let firstFailCode = 0

  for (const spec of specs) {
    try {
      const ran = await $.process.run(spec.argv, { cwd: spec.cwd, timeoutMs: CHECK_TIMEOUT_MS })
      if (ran.exitCode === 127 && s.customCommand === null) {
        missingTools.push(spec.label)
        continue
      }
      ranLabels.push(spec.label)
      if (ran.exitCode !== 0) {
        if (firstFailCode === 0) firstFailCode = ran.exitCode
        failures.push(`=== ${spec.label} (exit ${ran.exitCode}) ===\n${summarizeOutput(ran.stdout, ran.stderr)}`)
      }
    } catch (err) {
      if (s.customCommand === null && isMissingBinaryError(err)) {
        missingTools.push(spec.label)
        continue
      }
      if (firstFailCode === 0) firstFailCode = 127
      ranLabels.push(spec.label)
      failures.push(`=== ${spec.label} ===\ncheck failed to run: ${String(err).slice(0, 300)}`)
    }
  }

  if (ranLabels.length === 0 && missingTools.length > 0) {
    return { command: missingTools.join(' + '), exitCode: 0, summary: 'skipped missing tool(s)', missingTools }
  }

  return {
    command: ranLabels.join(' + '),
    exitCode: firstFailCode,
    summary: failures.length > 0 ? failures.join('\n\n') : 'ok',
    missingTools,
  }
}

export const register: Register = on => {
  let cwd = '/'

  on('session.start', async ($, e, next) => {
    cwd = e.cwd
    await $.command.register({
      name: 'check',
      description: 'Polyglot batch quality gate at Stop with a single-retry loop guard',
      argumentHint: 'now | set <command> | clear | on | off',
      immediate: true,
    })
    showStatus($, await read($, state))
    return next(e)
  })

  on('tool.call', async ($, e, next) => {
    const answer = await next(e)
    if (answer.deny !== undefined || answer.isError === true) return answer
    if (!WRITE_TOOLS.has(String(e.tool))) return answer
    const input = e as { file_path?: unknown; notebook_path?: unknown }
    const path = typeof input.file_path === 'string' ? input.file_path
      : typeof input.notebook_path === 'string' ? input.notebook_path
      : ''
    if (!shouldTrackPath(path)) return answer
    const nextState = await update($, state, s => ({
      ...s,
      dirtyFiles: s.dirtyFiles.includes(path) ? s.dirtyFiles : [...s.dirtyFiles, path],
    }))
    showStatus($, nextState)
    return answer
  })

  on('prompt.submit', async ($, e, next) => {
    if (e.command === undefined && (await isPerson($, e.origin))) {
      await update($, state, s => ({ ...s, retriedThisCycle: false }))
    }
    return next(e)
  })

  on('classic.Stop', async ($, e, next) => {
    const s = await read($, state)
    if (!s.isOn || s.dirtyFiles.length === 0) return next(e)
    cwd = await $.session.cwd().then(c => (typeof c === 'string' && c !== '' ? c : cwd), () => cwd)

    const isRetryAlreadyActive = e.stop_hook_active === true || s.retriedThisCycle
    const outcome = await runChecks($, cwd, s)
    if (outcome === null) {
      const cleared = await update($, state, prev => ({ ...prev, dirtyFiles: [] }))
      showStatus($, cleared)
      return next(e)
    }

    if (outcome.missingTools.length > 0) {
      $.ui.toast(`check: skipped uninstalled tool(s): ${outcome.missingTools.join(', ')}`)
    }

    const now = await $.clock.now()
    // Clear dirtyFiles on pass OR when the single-retry cap stops so the next unrelated turn starts clean.
    const shouldClearDirty = outcome.exitCode === 0 || isRetryAlreadyActive
    const updated = await update($, state, prev => ({
      ...prev,
      dirtyFiles: shouldClearDirty ? [] : prev.dirtyFiles,
      retriedThisCycle: outcome.exitCode === 0 ? false : !isRetryAlreadyActive,
      lastResult: { command: outcome.command, exitCode: outcome.exitCode, summary: outcome.summary, at: now },
    }))
    showStatus($, updated)

    if (outcome.exitCode === 0) return next(e)

    if (isRetryAlreadyActive) {
      $.ui.toast(`check: ${outcome.command} still failing (exit ${outcome.exitCode}); stopping after single retry`)
      return next(e)
    }

    return {
      block: [
        `[check] \`${outcome.command}\` exited ${outcome.exitCode} after edits to ${s.dirtyFiles.length} file(s).`,
        'Fix the error(s) below once, then stop (this check retries at most once per turn):',
        '```',
        outcome.summary,
        '```',
      ].join('\n'),
    }
  })

  on('command.run', { command: 'check' }, async ($, e) => {
    cwd = await $.session.cwd().then(c => (typeof c === 'string' && c !== '' ? c : cwd), () => cwd)
    const args = e.args.trim()
    const current = await read($, state)
    if (args === '') {
      const detected = current.customCommand === null ? await detectChecks($, cwd, current.dirtyFiles) : []
      const label = current.customCommand ?? (detected.length > 0 ? detected.map(d => d.label).join(' + ') : '(none detected)')
      const lines = [
        `check: ${current.isOn ? 'on' : 'off'} | command: ${label}`,
        `pending edited files: ${current.dirtyFiles.length}`,
        current.lastResult === null
          ? 'last run: none'
          : `last run: \`${current.lastResult.command}\` exit ${current.lastResult.exitCode}`,
        '',
        USAGE,
      ]
      return { text: lines.join('\n') }
    }
    if (!(await isPerson($, e.origin))) {
      return { text: 'check: only the person typing /check directly can change or trigger check settings.' }
    }
    const verb = (args.split(/\s+/)[0] ?? '').toLowerCase()
    const rest = args.slice(verb.length).trim()

    if (verb === 'now') {
      const outcome = await runChecks($, cwd, current)
      if (outcome === null) return { text: 'check: no known project toolchain detected here. Use /check set <command> to name one.' }
      const now = await $.clock.now()
      const nextState = await update($, state, s => ({
        ...s,
        dirtyFiles: outcome.exitCode === 0 ? [] : s.dirtyFiles,
        lastResult: { command: outcome.command, exitCode: outcome.exitCode, summary: outcome.summary, at: now },
      }))
      showStatus($, nextState)
      return { text: `check: \`${outcome.command}\` exited ${outcome.exitCode}\n${outcome.summary}` }
    }
    if (verb === 'set') {
      if (rest === '') return { text: 'check: provide a command, e.g. /check set cargo test --workspace' }
      const nextState = await update($, state, s => ({ ...s, customCommand: rest }))
      showStatus($, nextState)
      return { text: `check: custom command set to \`${rest}\`.` }
    }
    if (verb === 'clear') {
      const nextState = await update($, state, s => ({ ...s, customCommand: null }))
      showStatus($, nextState)
      return { text: 'check: cleared custom command; returning to auto-detection.' }
    }
    if (verb === 'on' || verb === 'off') {
      const nextState = await update($, state, s => ({ ...s, isOn: verb === 'on' }))
      showStatus($, nextState)
      return { text: `check: switched ${verb} for this session.` }
    }
    return { text: USAGE }
  })
}
