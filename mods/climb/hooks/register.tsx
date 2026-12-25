import { atom, read, update } from 'claude-code'
import type { Register } from 'claude-code'

import type { Climb, ClimbStep } from '../types'

// Change the tag when Climb's fields change: it declines what an earlier
// version stored, which outlives a reload.
const climb = atom({ plugin: 'climb', key: 'climb' } as const, null, { shape: 'climb-3' })
const isHidden = atom({ plugin: 'climb', key: 'isHidden' } as const, false)
// The text of each prompt this mod queued that has not started a turn yet. A turn counts only if it
// carries one of them: the mark alone is something a person can type. In the session's state, so a
// reload between the queue and the turn does not lose it.
const ownPrompts = atom({ plugin: 'climb', key: 'ownPrompts' } as const, [])
const protectedHashes = atom({ plugin: 'climb', key: 'protectedHashes' } as const, {}, { shape: 'hashes-1' })

const SHA256_K = [
  0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
  0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
  0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
  0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
  0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
  0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
  0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
  0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
]

/** Zero-import FIPS 180-4 SHA-256 over UTF-8 text (mod sandbox forbids Node built-in imports). */
export function sha256Text(text: string): string {
  const bytes = new TextEncoder().encode(text)
  const bitLen = bytes.length * 8
  const paddedLen = Math.ceil((bytes.length + 9) / 64) * 64
  const buf = new Uint8Array(paddedLen)
  buf.set(bytes)
  buf[bytes.length] = 0x80
  const view = new DataView(buf.buffer)
  view.setUint32(paddedLen - 8, Math.floor(bitLen / 0x100000000), false)
  view.setUint32(paddedLen - 4, bitLen >>> 0, false)
  let h0 = 0x6a09e667, h1 = 0xbb67ae85, h2 = 0x3c6ef372, h3 = 0xa54ff53a
  let h4 = 0x510e527f, h5 = 0x9b05688c, h6 = 0x1f83d9ab, h7 = 0x5be0cd19
  const w = new Uint32Array(64)
  const rotr = (x: number, n: number) => (x >>> n) | (x << (32 - n))
  for (let off = 0; off < paddedLen; off += 64) {
    for (let i = 0; i < 16; i++) w[i] = view.getUint32(off + i * 4, false)
    for (let i = 16; i < 64; i++) {
      const s0 = rotr(w[i - 15]!, 7) ^ rotr(w[i - 15]!, 18) ^ (w[i - 15]! >>> 3)
      const s1 = rotr(w[i - 2]!, 17) ^ rotr(w[i - 2]!, 19) ^ (w[i - 2]! >>> 10)
      w[i] = (w[i - 16]! + s0 + w[i - 7]! + s1) >>> 0
    }
    let a = h0, b = h1, c = h2, d = h3, e = h4, f = h5, g = h6, h = h7
    for (let i = 0; i < 64; i++) {
      const S1 = rotr(e, 6) ^ rotr(e, 11) ^ rotr(e, 25)
      const ch = (e & f) ^ (~e & g)
      const t1 = (h + S1 + ch + SHA256_K[i]! + w[i]!) >>> 0
      const S0 = rotr(a, 2) ^ rotr(a, 13) ^ rotr(a, 22)
      const maj = (a & b) ^ (a & c) ^ (b & c)
      const t2 = (S0 + maj) >>> 0
      h = g; g = f; f = e; e = (d + t1) >>> 0; d = c; c = b; b = a; a = (t1 + t2) >>> 0
    }
    h0 = (h0 + a) >>> 0; h1 = (h1 + b) >>> 0; h2 = (h2 + c) >>> 0; h3 = (h3 + d) >>> 0
    h4 = (h4 + e) >>> 0; h5 = (h5 + f) >>> 0; h6 = (h6 + g) >>> 0; h7 = (h7 + h) >>> 0
  }
  return [h0, h1, h2, h3, h4, h5, h6, h7].map(n => n.toString(16).padStart(8, '0')).join('')
}

async function snapshotProtected(
  $: any,
  cwd: string,
  paths: readonly string[],
  existing: Record<string, string> = {},
): Promise<{ hashes: Record<string, string>; hashed: string[]; unhashed: string[] }> {
  const hashes: Record<string, string> = {}
  const hashed: string[] = []
  const unhashed: string[] = []
  for (const raw of paths) {
    const abs = absolute(cwd, raw)
    const real = await landing($, abs)
    if (abs in existing || real in existing) continue
    try {
      const content = await $.fs.read(real)
      if (typeof content === 'string') {
        hashes[real] = sha256Text(content)
        hashed.push(raw)
      } else {
        unhashed.push(raw)
      }
    } catch {
      // Directory or not-yet-created path: Edit/Write guard enforces path prefix blocking;
      // report transparently that SHA-256 verification applies to readable files.
      unhashed.push(raw)
    }
  }
  return { hashes, hashed, unhashed }
}

async function detectTamperedProtected($: any, expected: Record<string, string>): Promise<string | null> {
  for (const [abs, wantHash] of Object.entries(expected)) {
    try {
      const content = await $.fs.read(abs)
      if (typeof content !== 'string' || sha256Text(content) !== wantHash) return abs
    } catch {
      return abs
    }
  }
  return null
}

const LOG = '.climb-log.tsv'
// Every prompt this mod queues starts with it, so a turn can tell its own from the person's.
export const MARK = '[climb]'
const WRITE_TOOLS = new Set(['Edit', 'Write', 'NotebookEdit', 'MultiEdit'])
const USAGE = [
  'Usage:',
  '  /climb <budget> [--in <dir>] <check command>   start: run the check after every iteration until it exits 0',
  '                                    --in runs the check, keeps the log and resolves protected paths in <dir>',
  '  /climb protect <path> [...]       refuse edit-tool changes to these paths (relative to the folder the climb runs in: the session folder, or --in)',
  '  /climb stall <n>                  stop after n iterations with no better score (default 5)',
  '  /climb ceiling <percent> [5h]      end the climb when the weekly (or 5-hour) usage window reaches it',
  '  /climb stop                       end the climb',
  '  /climb                            show the climb and its last steps',
  'A score is read from the check output as "score: <number>" (last one wins), higher is better.',
].join('\n')

export function parseScore(output: string): number | null {
  const all = [...output.matchAll(/score\s*[:=]\s*(-?\d+(?:\.\d+)?)/gi)]
  const last = all[all.length - 1]
  return last === undefined ? null : Number(last[1])
}

export function absolute(cwd: string, path: string): string {
  const joined = path.startsWith('/') ? path : `${cwd.replace(/\/$/, '')}/${path}`
  const parts: string[] = []
  for (const part of joined.split('/')) {
    if (part === '' || part === '.') continue
    if (part === '..') parts.pop()
    else parts.push(part)
  }
  return `/${parts.join('/')}`
}

export function isUnder(target: string, root: string): boolean {
  return target === root || target.startsWith(root === '/' ? '/' : `${root}/`)
}

/** Why the climb should stop after its latest step, or null to continue. */
export function stopReason(c: Climb): string | null {
  const last = c.steps[c.steps.length - 1]
  if (last === undefined) return null
  if (last.exitCode === 0) return `bar met: the check passed at iteration ${last.iteration}`
  if (c.steps.length >= c.budget) return `budget spent: ${c.budget} iterations without the check passing`
  const scored = c.steps.filter(s => s.score !== null)
  if (scored.length > 0) {
    const best = Math.max(...scored.map(s => s.score as number))
    const bestAt = scored.findIndex(s => s.score === best)
    // iterations since the best one, none of them better
    if (scored.length - 1 - bestAt >= c.stall) {
      return `stalled: ${c.stall} iterations without beating the best score (${best})`
    }
  }
  return null
}

function tsv(c: Climb): string {
  const rows = c.steps.map(s => [s.iteration, s.exitCode, s.score ?? '', s.checkMs, s.turnMs].join('\t'))
  return ['iteration\texit\tscore\tcheck_ms\tturn_ms', ...rows].join('\n') + '\n'
}

function tail(text: string, lines: number): string {
  return text.trimEnd().split('\n').slice(-lines).join('\n')
}

function describe(c: Climb): string {
  const head = c.isActive ? 'Climb running' : `Climb ended (${c.stopReason ?? 'stopped'})`
  const rows = c.steps
    .slice(-10)
    .map(s => `  #${s.iteration}  exit ${s.exitCode}  score ${s.score ?? '-'}  check ${s.checkMs} ms  turn ${s.turnMs} ms`)
  return [
    `${head}: \`${c.check}\`, ${c.steps.length}/${c.budget} iterations, stall ${c.stall}`,
    `Protected: ${c.protect.length === 0 ? '(none)' : c.protect.join(', ')}; the log ${LOG} always.`,
    ...rows,
  ].join('\n')
}

/** The person's own Enter: at a terminal, through Remote Control, or in an app that draws the session. */
async function isPerson($: any, origin: { kind: string }): Promise<boolean> {
  if (origin.kind === 'composer' || origin.kind === 'bridge') return true
  return origin.kind === 'sdk' && (await $.session.surfaces()).length > 0
}

/**
 * Where an absolute path lands: the nearest part of it that exists, resolved, with the rest joined on.
 * A file that is not there yet has no real path of its own, but the folder it would go in does.
 */
async function landing($: any, path: string): Promise<string> {
  const rest: string[] = []
  let here = path
  for (;;) {
    try {
      const real = (await $.fs.stat(here, { resolve: true })).realPath
      if (real !== undefined) return absolute('/', [real, ...rest].join('/'))
    } catch {
      // not there: look at its folder
    }
    const cut = here.lastIndexOf('/')
    if (cut <= 0) return path
    rest.unshift(here.slice(cut + 1))
    here = here.slice(0, cut)
  }
}

function ended(reason: string) {
  return (x: Climb | null) => (x === null ? x : { ...x, isActive: false, isPending: false, stopReason: reason })
}

/** Queues the next iteration. A refusal ends the climb, which would otherwise sit active with nothing queued. */
async function queue($: any, text: string) {
  await update($, ownPrompts, (held: string[]) => [...held, text].slice(-20))
  try {
    await $.prompt.submit({ text })
  } catch {
    await update($, ownPrompts, (held: string[]) => held.filter(p => p !== text))
    const reason = 'the next iteration prompt could not be queued'
    await update($, climb, ended(reason))
    $.ui.status(undefined)
    $.ui.toast(`climb stopped: ${reason}`)
  }
}

export const register: Register = on => {
  let cwd = '/'
  // Whether the main-loop turn now running was started by this mod's own prompt.
  let isOwnTurn = false

  on('session.start', async ($, e, next) => {
    cwd = e.cwd
    await $.command.register({
      name: 'climb',
      description: 'Iterate on a goal until a check command passes: the mod runs the check after every iteration',
      argumentHint: '<budget> [--in <dir>] <check command> | protect <path> | ceiling <percent> | stall <n> | stop',
      immediate: true,
    })
    return next(e)
  })

  on('command.run', { command: 'climb' }, async ($, e) => {
    // The session's folder now, not the one it started in: the desktop app starts a session in a
    // spare folder under ~/.claude and only then moves it to the project.
    cwd = await $.session.cwd().then(c => (typeof c === 'string' && c !== '' ? c : cwd), () => cwd)
    const args = e.args.trim()
    const current = await read($, climb)

    if (args === '') {
      return { text: current === null ? USAGE : describe(current) }
    }
    // A climb runs a shell command after every turn: starting, changing or ending one is the person's.
    if (!(await isPerson($, e.origin))) return { text: 'Only you, typing /climb yourself, can start or change a climb. Plain /climb shows it.' }
    if (args === 'stop') {
      if (current === null || !current.isActive) return { text: 'No climb is running.' }
      await update($, climb, ended('stopped by /climb stop'))
      $.ui.status(undefined)
      return { text: 'Climb stopped. An iteration prompt already queued is dropped.' }
    }
    const protect = args.match(/^protect\s+(.+)$/)
    if (protect) {
      const paths = (protect[1] ?? '').split(/\s+/)
      if (current === null) return { text: 'Start a climb first, then protect paths.' }
      const merged = [...new Set([...current.protect, ...paths])]
      await update($, climb, c => (c === null ? c : { ...c, protect: merged }))
      const existing = await read($, protectedHashes)
      // Hash only newly protected files and never overwrite already-recorded digests (prevents blessing tampered files).
      const snap = await snapshotProtected($, current.cwd, paths, existing)
      await update($, protectedHashes, prev => ({ ...snap.hashes, ...prev }))
      const note = snap.unhashed.length > 0
        ? ` Note: ${snap.unhashed.join(', ')} could not be SHA-256 hashed (directory or unreadable) and are guarded via Edit/Write path blocking only.`
        : ' SHA-256 digests are verified after each turn while the climb runs.'
      return { text: `Protected: ${paths.join(', ')}. Edit-tool changes to them are refused.${note}` }
    }
    const stall = args.match(/^stall\s+(\d+)$/)
    if (stall) {
      if (current === null) return { text: 'Start a climb first.' }
      if (Number(stall[1]) < 1) return { text: 'The stall limit is at least 1 iteration.', exitCode: 1 }
      await update($, climb, c => (c === null ? c : { ...c, stall: Number(stall[1] ?? '5') }))
      return { text: `Stall limit set to ${stall[1]} iterations.` }
    }
    const ceiling = args.match(/^ceiling\s+(\d+(?:\.\d+)?)%?(\s+5h)?$/)
    if (ceiling) {
      if (current === null) return { text: 'Start a climb first.' }
      const percent = Number(ceiling[1] ?? '0')
      if (percent <= 0 || percent > 100) return { text: 'The ceiling is a percent above 0 and at most 100.', exitCode: 1 }
      const window = ceiling[2] === undefined ? 'seven_day' : 'five_hour'
      await update($, climb, c => (c === null ? c : { ...c, ceiling: percent, ceilingWindow: window }))
      const { rateLimits } = await $.session.usage()
      const reading = rateLimits.find(l => l.kind === window)
      return {
        text: `The climb ends when ${window === 'seven_day' ? 'the weekly window' : 'the 5-hour window'} reaches ${percent}%.` +
          (reading === undefined ? ' There is no reading for that window yet, and off a subscription there never is.' : ` It is at ${reading.percentUsed}% now.`),
      }
    }
    const start = args.match(/^(\d+)\s+(?:--in\s+(\S+)\s+)?(.+)$/)
    if (!start) return { text: USAGE, exitCode: 1 }

    const fresh: Climb = {
      isActive: true,
      isPending: true,
      check: start[3] ?? '',
      budget: Math.max(1, Number(start[1] ?? '1')),
      stall: current?.stall ?? 5,
      ceiling: current?.ceiling ?? null,
      ceilingWindow: current?.ceilingWindow ?? 'seven_day',
      protect: current?.protect ?? [],
      cwd: start[2] === undefined ? cwd : absolute(cwd, start[2]),
      steps: [],
      stopReason: null,
    }
    await update($, climb, () => fresh)
    const initialSnap = await snapshotProtected($, fresh.cwd, fresh.protect)
    await update($, protectedHashes, () => initialSnap.hashes)
    await update($, isHidden, () => false)
    $.ui.status(`climb 0/${fresh.budget}`)
    // A command hook may not submit (it would wait on the turn it holds): queue it once this hook has returned.
    const first =
      `${MARK} A climb has started. The climb mod runs \`${fresh.check}\` itself after each of your turns, ` +
      `up to ${fresh.budget} iterations, and only its result counts. Make one change toward making it pass, ` +
      'then end your turn. Do not edit the check or anything it reads to pass it.'
    $.clock.after(0, () => void queue($, first))
    return { text: `Climb started on \`${fresh.check}\`, budget ${fresh.budget}. A fresh start discards any earlier climb's history.` }
  })

  // Pushed by the host when a window moves a whole point. A queued iteration is dropped below.
  on('session.measure', async ($, e, next) => {
    if (e.changed.includes('rateLimits')) {
      const c = await read($, climb)
      if (c !== null && c.isActive && c.ceiling !== null) {
        const used = e.rateLimits.find(l => l.kind === c.ceilingWindow)?.percentUsed
        if (used !== undefined && used >= c.ceiling) {
          const reason = `spend ceiling: ${used}% of the ${c.ceilingWindow === 'seven_day' ? 'weekly' : '5-hour'} window, past ${c.ceiling}%`
          await update($, climb, ended(reason))
          $.ui.status(undefined)
          $.ui.toast(`climb stopped: ${reason}`)
        }
      }
    }
    return next(e)
  })

  // A climb prompt queued before a stop never reaches the model.
  on('prompt.submit', async ($, e, next) => {
    if (e.text.includes(MARK) && e.origin.kind === 'plugin') {
      const c = await read($, climb)
      if (c === null || !c.isActive) return { drop: 'climb: the climb ended before this iteration started' }
    }
    return next(e)
  })

  on('turn.start', async ($, e, next) => {
    if (e.agentId === undefined) {
      // The engine may wrap a plugin's prompt in a header, so the mark is looked for anywhere.
      const held = await read($, ownPrompts)
      const at = e.text.includes(MARK) ? held.findIndex(p => e.text.includes(p)) : -1
      isOwnTurn = at >= 0
      if (at >= 0) await update($, ownPrompts, (now: string[]) => now.filter((_, i) => i !== at))
      if (isOwnTurn) await update($, climb, x => (x === null ? x : { ...x, isPending: false }))
    }
    return next(e)
  })

  on('tool.call', async ($, e, next) => {
    if (!WRITE_TOOLS.has(String(e.tool))) return next(e)
    const c = await read($, climb)
    if (c === null || !c.isActive) return next(e)
    const input = e as { file_path?: unknown; notebook_path?: unknown }
    const path = typeof input.file_path === 'string' ? input.file_path
      : typeof input.notebook_path === 'string' ? input.notebook_path
      : null
    if (path === null) return next(e)
    const target = absolute(c.cwd, path)
    const roots = [...c.protect, LOG].map(p => absolute(c.cwd, p))
    // Spellings first; then where each lands, so a link into a protected root is caught too, even
    // for a file that is not there yet (its nearest existing folder is resolved, the rest joined on).
    const real = await landing($, target)
    const realRoots = await Promise.all(roots.map(r => landing($, r)))
    if ([...roots, ...realRoots].some(r => isUnder(target, r) || isUnder(real, r))) {
      return { deny: `climb: ${path} is protected while the climb runs. Make the check pass without changing it.` }
    }
    return next(e)
  }).catch(($, e, next) => (next.called ? next(e) : { deny: 'climb: its guard failed, so the edit is refused.' }))

  on('turn.complete', async ($, e, next) => {
    const done = await next(e)
    if (e.agentId !== undefined) return done
    const c = await read($, climb)
    if (c === null || !c.isActive) return done
    // A turn the person started while the mod's own prompt waits is theirs, not an iteration.
    if (!isOwnTurn) return done

    if (e.reason !== 'answer') {
      await update($, climb, ended(`paused: the turn ended by ${e.reason}`))
      $.ui.status(undefined)
      $.ui.toast(`climb stopped: the turn ended by ${e.reason}. /climb ${c.budget} ${c.check} starts a fresh climb.`)
      return done
    }

    // Verify SHA-256 digests of protected files before trusting the check command (catches out-of-band shell tampering).
    const hashes = await read($, protectedHashes)
    if (Object.keys(hashes).length > 0) {
      const tampered = await detectTamperedProtected($, hashes)
      if (tampered !== null) {
        const reason = `protected path tampered: ${tampered} changed outside protected edit guards`
        await update($, climb, ended(reason))
        $.ui.status(undefined)
        $.ui.toast(`climb stopped: ${reason}`)
        return done
      }
    }

    const turnMs = Math.round(e.durationMs)
    const t0 = await $.clock.now()
    let exitCode = 0
    let output = ''
    let failure: string | null = null
    try {
      const ran = await $.process.run(['sh', '-c', c.check], { cwd: c.cwd, timeoutMs: 600_000 })
      exitCode = ran.exitCode
      output = `${ran.stdout}\n${ran.stderr}`
    } catch (err) {
      failure = `the check did not finish within ten minutes or could not start (${String(err).slice(0, 200)})`
    }
    const checkMs = Math.round((await $.clock.now()) - t0)

    // Built from the state as it is now, not as it was before the check: a stop,
    // a protect or a stall change made while the check ran stands.
    let step: ClimbStep | null = null
    let reason: string | null = null
    const after = await update($, climb, x => {
      if (x === null || !x.isActive) return x
      if (failure !== null) {
        reason = failure
        return ended(failure)(x)
      }
      step = { iteration: x.steps.length + 1, exitCode, score: parseScore(output), checkMs, turnMs }
      const grown: Climb = { ...x, steps: [...x.steps, step] }
      reason = stopReason(grown)
      return reason === null ? { ...grown, isPending: true } : ended(reason)(grown)
    })
    if (after === null) return done
    if (step === null && reason === null) return done // stopped while the check ran

    try {
      await $.fs.write(`${after.cwd.replace(/\/$/, '')}/${LOG}`, tsv(after))
    } catch {
      // The log file is a convenience; the state holds the same rows.
    }

    if (reason !== null) {
      $.ui.status(undefined)
      $.ui.toast(`climb: ${reason}`)
      return done
    }
    const s = step as ClimbStep | null
    if (s === null) return done
    $.ui.status(`climb ${s.iteration}/${after.budget}`)
    const best = after.steps.reduce<number | null>((b, x) => (x.score === null ? b : b === null ? x.score : Math.max(b, x.score)), null)
    await queue($, [
        `${MARK} Iteration ${s.iteration} of ${after.budget}: the check \`${after.check}\` exited ${s.exitCode}` +
          (s.score === null ? '.' : `, score ${s.score} (best ${best}).`),
        'Its last lines:',
        '```',
        tail(output, 30),
        '```',
        'Make one change toward passing it, then end your turn; the check runs again by itself.' +
          (after.protect.length > 0 ? ` Protected, and refused: ${after.protect.join(', ')}.` : ''),
      ].join('\n'))
    return done
  })

  on('ui.render', { component: 'AbovePrompt' }, async ($, e, next) => {
    const c = await read($, climb)
    if (c === null || e.props.hasSurvey || (await read($, isHidden))) return next(e)
    const { Box, Button, Text } = $.ui.resolve(e)
    const last = c.steps[c.steps.length - 1]
    const trail = c.steps
      .slice(-12)
      .map(s => (s.exitCode === 0 ? '●' : '○'))
      .join('')
    const head = c.isActive ? `climb ${c.steps.length}/${c.budget}` : `climb ended: ${(c.stopReason ?? 'stopped').replace(/\s+/g, ' ')}`
    const detail = last === undefined
      ? ' waiting for the first iteration'
      : ` ${trail}  exit ${last.exitCode}${last.score === null ? '' : `  score ${last.score}`}  check ${(last.checkMs / 1000).toFixed(1)}s  turn ${(last.turnMs / 1000).toFixed(1)}s`

    return (
      <Box>
        <Text dimColor wrap="truncate-end">
          {head}
          {detail}{' '}
        </Text>
        {c.isActive ? (
          <Button
            key="stop"
            label="Stop"
            onPress={async () => {
              await update($, climb, ended('stopped from the band'))
              $.ui.status(undefined)
            }}
          />
        ) : (
          <Button key="hide" label="Hide" onPress={() => update($, isHidden, () => true)} />
        )}
      </Box>
    )
  })
}
