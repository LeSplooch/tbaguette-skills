import { atom, read, update } from 'claude-code'
import type { EngineInterface, PromptOrigin, Register } from 'claude-code'

import type { CanvasSession } from '../types'

const SHAPE = 'canvas-1'
const session = atom({ plugin: 'canvas', key: 'session' } as const, null, { shape: SHAPE })
const deliveredThisStop = atom({ plugin: 'canvas', key: 'deliveredThisStop' } as const, false)

const CMD_TIMEOUT_MS = 10_000
const USAGE = [
  'Usage:',
  '  /canvas plan <file>    open an offline Plan Canvas for review and annotations',
  '  /canvas ui <file>      open an offline Shadow-DOM UI Canvas for visual edits',
  '  /canvas status         show the active canvas session and pending review count',
  '  /canvas close          stop the active loopback canvas server cleanly',
].join('\n')

type PendingFeedback = {
  id: number
  verdict: string
  summary: string
  annotations?: { selector: string; quote: string; comment: string }[]
}

async function isPerson($: EngineInterface, origin: Pick<PromptOrigin, 'kind'>): Promise<boolean> {
  if (origin.kind === 'composer' || origin.kind === 'bridge') return true
  return origin.kind === 'sdk' && (await $.session.surfaces()).length > 0
}

function showStatus($: EngineInterface, s: CanvasSession | null) {
  $.ui.status(s === null ? undefined : `canvas (${s.mode})`)
}

function formatFeedback(items: readonly PendingFeedback[]): string {
  const lines = ['[canvas] Review feedback received from the person via local Canvas:']
  for (const item of items) {
    lines.push(`- Verdict: ${item.verdict}${item.summary ? ` — ${item.summary}` : ''}`)
    for (const ann of item.annotations ?? []) {
      lines.push(`  * [${ann.selector}] "${ann.quote}" -> ${ann.comment}`)
    }
  }
  return lines.join('\n')
}

async function findAtelierBin($: EngineInterface, cwd: string): Promise<string> {
  const local = `${cwd.replace(/\/$/, '')}/site/atelier`
  try {
    await $.fs.stat(local)
    return local
  } catch {
    return 'atelier'
  }
}

export const register: Register = on => {
  let cwd = '/'

  on('session.start', async ($, e, next) => {
    cwd = e.cwd
    await $.command.register({
      name: 'canvas',
      description: 'Open an offline Plan Canvas or UI Canvas and deliver verdicts/edits back to the session',
      argumentHint: 'plan <file> | ui <file> | status | close',
      immediate: true,
    })
    const active = await read($, session)
    showStatus($, active)
    const answer = await next(e)
    if (active !== null) {
      $.ui.toast(`canvas: active ${active.mode} session open for ${active.file}`)
    }
    return answer
  })

  on('prompt.submit', async ($, e, next) => {
    if (e.command === undefined && (await isPerson($, e.origin))) {
      await update($, deliveredThisStop, () => false)
    }
    return next(e)
  })

  // Pending-feedback backstop at Stop: uses two-phase take -> confirm (or abort on error),
  // guarded against infinite Stop loops via stop_hook_active and deliveredThisStop.
  on('classic.Stop', async ($, e, next) => {
    const active = await read($, session)
    if (active === null) return next(e)
    if (e.stop_hook_active === true || (await read($, deliveredThisStop))) return next(e)

    cwd = await $.session.cwd().then(c => (typeof c === 'string' && c !== '' ? c : cwd), () => cwd)
    const bin = await findAtelierBin($, cwd)
    const claimId = `stop-${await $.clock.now()}`
    let items: PendingFeedback[] = []
    try {
      const taken = await $.process.run(
        [bin, 'canvas', 'pending', '--state-file', active.stateFile, '--take', claimId],
        { cwd, timeoutMs: CMD_TIMEOUT_MS },
      )
      if (taken.exitCode !== 0) return next(e)
      const parsed = JSON.parse(taken.stdout) as { items?: PendingFeedback[] }
      items = Array.isArray(parsed.items) ? parsed.items : []
    } catch {
      return next(e)
    }

    if (items.length === 0) return next(e)

    try {
      const confirmed = await $.process.run(
        [bin, 'canvas', 'pending', '--state-file', active.stateFile, '--confirm', claimId],
        { cwd, timeoutMs: CMD_TIMEOUT_MS },
      )
      if (confirmed.exitCode !== 0) {
        throw new Error(`confirm failed with exit ${confirmed.exitCode}`)
      }
      await update($, deliveredThisStop, () => true)
      return { block: formatFeedback(items) }
    } catch {
      // Abort claim if confirming failed so feedback stays durable for the next attempt.
      await $.process.run(
        [bin, 'canvas', 'pending', '--state-file', active.stateFile, '--abort', claimId],
        { cwd, timeoutMs: CMD_TIMEOUT_MS },
      ).catch(() => undefined)
      return next(e)
    }
  })

  on('command.run', { command: 'canvas' }, async ($, e) => {
    cwd = await $.session.cwd().then(c => (typeof c === 'string' && c !== '' ? c : cwd), () => cwd)
    const args = e.args.trim()
    const current = await read($, session)
    if (args === '' || args.toLowerCase() === 'status') {
      if (current === null) return { text: `canvas: no active session.\n\n${USAGE}` }
      return {
        text: [
          `canvas (${current.mode}): ${current.file}`,
          `state file: ${current.stateFile}`,
          `url: ${current.url}`,
        ].join('\n'),
      }
    }
    if (!(await isPerson($, e.origin))) {
      return { text: 'canvas: only the person typing /canvas directly can open or close a canvas server.' }
    }

    const parts = args.split(/\s+/)
    const verb = (parts[0] ?? '').toLowerCase()
    const target = args.slice(verb.length).trim()
    const bin = await findAtelierBin($, cwd)

    if (verb === 'close' || verb === 'end' || verb === 'stop') {
      if (current === null) return { text: 'canvas: no active session to close.' }
      await $.process.run([bin, 'canvas', 'end', '--state-file', current.stateFile], { cwd, timeoutMs: CMD_TIMEOUT_MS }).catch(() => undefined)
      await update($, session, () => null)
      await update($, deliveredThisStop, () => false)
      showStatus($, null)
      return { text: `canvas: closed ${current.mode} session for ${current.file}.` }
    }

    if (verb === 'plan' || verb === 'ui') {
      if (target === '') return { text: `canvas: provide a file path, e.g. /canvas ${verb} path/to/file` }
      // Stop any existing session before starting a new one so no orphan server lingers.
      if (current !== null) {
        await $.process.run([bin, 'canvas', 'end', '--state-file', current.stateFile], { cwd, timeoutMs: CMD_TIMEOUT_MS }).catch(() => undefined)
      }
      try {
        // Launch detached; let atelier write its private 0o600 XDG state file outside cwd.
        const launched = await $.process.run(
          [bin, 'canvas', verb, target, '--detach'],
          { cwd, timeoutMs: CMD_TIMEOUT_MS },
        )
        if (launched.exitCode !== 0) {
          return { text: `canvas: failed to start (${launched.stderr.trim() || `exit ${launched.exitCode}`}).` }
        }
        const info = JSON.parse(launched.stdout) as { url?: string; stateFile?: string }
        if (!info.stateFile) {
          return { text: 'canvas: launcher did not return a private stateFile path.' }
        }
        const opened: CanvasSession = {
          mode: verb,
          file: target,
          stateFile: info.stateFile,
          url: info.url ?? 'http://127.0.0.1/',
          startedAt: await $.clock.now(),
        }
        await update($, session, () => opened)
        await update($, deliveredThisStop, () => false)
        showStatus($, opened)
        return { text: `canvas (${verb}) opened for ${target}: ${opened.url}` }
      } catch (err) {
        return { text: `canvas: failed to launch server (${String(err).slice(0, 200)}).` }
      }
    }

    return { text: USAGE }
  })
}
