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

export type DetectedCheck = { label: string; argv: string[] }

async function fileExists($: EngineInterface, path: string): Promise<boolean> {
  try {
    await $.fs.stat(path)
    return true
  } catch {
    return false
  }
}

/** Auto-detects the project's fast compile/lint/typecheck command without invoking package downloaders. */
export async function detectCheck($: EngineInterface, cwd: string, files: readonly string[]): Promise<DetectedCheck | null> {
  const root = cwd.replace(/\/$/, '')
  const exts = new Set(files.map(f => (f.includes('.') ? f.slice(f.lastIndexOf('.')).toLowerCase() : '')))

  if ((exts.has('.rs') || exts.size === 0) && (await fileExists($, `${root}/Cargo.toml`))) {
    return { label: 'cargo check', argv: ['cargo', 'check', '--quiet'] }
  }
  if ((exts.has('.ts') || exts.has('.tsx') || exts.has('.mts') || exts.has('.cts') || exts.size === 0) && (await fileExists($, `${root}/tsconfig.json`))) {
    const localTsc = `${root}/node_modules/.bin/tsc`
    if (await fileExists($, localTsc)) {
      return { label: 'tsc --noEmit', argv: [localTsc, '--noEmit'] }
    }
    return { label: 'tsc --noEmit', argv: ['tsc', '--noEmit'] }
  }
  if ((exts.has('.js') || exts.has('.jsx') || exts.has('.ts') || exts.has('.tsx') || exts.size === 0) && ((await fileExists($, `${root}/biome.json`)) || (await fileExists($, `${root}/biome.jsonc`)))) {
    const localBiome = `${root}/node_modules/.bin/biome`
    if (await fileExists($, localBiome)) {
      return { label: 'biome check', argv: [localBiome, 'check', '.'] }
    }
    return { label: 'biome check', argv: ['biome', 'check', '.'] }
  }
  if ((exts.has('.py') || exts.size === 0) && ((await fileExists($, `${root}/ruff.toml`)) || (await fileExists($, `${root}/.ruff.toml`)) || (await fileExists($, `${root}/pyproject.toml`)))) {
    return { label: 'ruff check', argv: ['ruff', 'check', '.'] }
  }
  if ((exts.has('.go') || exts.size === 0) && (await fileExists($, `${root}/go.mod`))) {
    return { label: 'go vet', argv: ['go', 'vet', './...'] }
  }
  return null
}

function summarizeOutput(stdout: string, stderr: string): string {
  const combined = `${stdout}\n${stderr}`.trim()
  if (combined === '') return '(no output)'
  return combined.split('\n').slice(-20).join('\n').slice(-1800)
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
  $.ui.status(s.lastResult.exitCode === 0 ? `check ok` : `check fail (${s.lastResult.exitCode})`)
}

async function runCheck($: EngineInterface, cwd: string, s: CheckState): Promise<{ command: string; exitCode: number; summary: string } | null> {
  let label = ''
  let argv: string[] = []
  if (s.customCommand !== null) {
    label = s.customCommand
    argv = ['sh', '-c', s.customCommand]
  } else {
    const detected = await detectCheck($, cwd, s.dirtyFiles)
    if (detected === null) return null
    label = detected.label
    argv = detected.argv
  }
  try {
    const ran = await $.process.run(argv, { cwd, timeoutMs: CHECK_TIMEOUT_MS })
    return {
      command: label,
      exitCode: ran.exitCode,
      summary: summarizeOutput(ran.stdout, ran.stderr),
    }
  } catch (err) {
    return {
      command: label,
      exitCode: 127,
      summary: `check failed to run: ${String(err).slice(0, 300)}`,
    }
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
    // A brand-new user turn resets the single-retry cycle so each user request gets one fresh retry.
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
    const outcome = await runCheck($, cwd, s)
    if (outcome === null) {
      const cleared = await update($, state, prev => ({ ...prev, dirtyFiles: [] }))
      showStatus($, cleared)
      return next(e)
    }

    const now = await $.clock.now()
    const updated = await update($, state, prev => ({
      ...prev,
      dirtyFiles: outcome.exitCode === 0 ? [] : prev.dirtyFiles,
      retriedThisCycle: outcome.exitCode === 0 ? false : true,
      lastResult: { ...outcome, at: now },
    }))
    showStatus($, updated)

    if (outcome.exitCode === 0) return next(e)

    // Single-retry guard: never trap the session in an infinite Stop loop.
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
      const detected = current.customCommand === null ? await detectCheck($, cwd, current.dirtyFiles) : null
      const lines = [
        `check: ${current.isOn ? 'on' : 'off'} | command: ${current.customCommand ?? detected?.label ?? '(none detected)'}`,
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
      const outcome = await runCheck($, cwd, current)
      if (outcome === null) return { text: 'check: no known project toolchain detected here. Use /check set <command> to name one.' }
      const now = await $.clock.now()
      const nextState = await update($, state, s => ({
        ...s,
        dirtyFiles: outcome.exitCode === 0 ? [] : s.dirtyFiles,
        lastResult: { ...outcome, at: now },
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
