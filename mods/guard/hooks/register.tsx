import { atom, read, update } from 'claude-code'
import type { EngineInterface, PromptOrigin, Register } from 'claude-code'

import type { GuardState } from '../types'

const SHAPE = 'guard-1'
const INITIAL: GuardState = {
  isOn: true,
  isDestructiveBlocked: false,
  allowOnce: 0,
  unlocked: [],
  blockedCount: 0,
}

const state = atom({ plugin: 'guard', key: 'state' } as const, INITIAL, { shape: SHAPE })

const WRITE_TOOLS = new Set(['Edit', 'Write', 'MultiEdit', 'NotebookEdit'])
const WRAPPERS = new Set([
  'env', 'command', 'exec', 'time', 'nice', 'nohup', 'sudo', 'builtin',
  '!', '{', 'if', 'then', 'else', 'do', 'while', 'until',
])
const GIT_VALUE_OPTIONS = new Set([
  '-C', '-c', '--git-dir', '--work-tree', '--namespace', '--config-env', '--super-prefix',
])
const HOOK_BYPASS_SUBCOMMANDS = new Set(['commit', 'push', 'merge', 'rebase', 'cherry-pick', 'am'])

const PROTECTED_EXACT = new Set([
  'biome.json',
  'biome.jsonc',
  'ruff.toml',
  '.ruff.toml',
  'rustfmt.toml',
  '.rustfmt.toml',
  'clippy.toml',
  '.clippy.toml',
  '.golangci.yml',
  '.golangci.yaml',
  'tsconfig.json',
  '.rubocop.yml',
  'checkstyle.xml',
  '.editorconfig',
  'deny.toml',
])

const PROTECTED_PATTERNS = [
  /^\.eslintrc(?:\.[a-z0-9]+)?$/i,
  /^eslint\.config\.[a-z0-9]+$/i,
  /^\.prettierrc(?:\.[a-z0-9]+)?$/i,
  /^prettier\.config\.[a-z0-9]+$/i,
  /^\.stylelintrc(?:\.[a-z0-9]+)?$/i,
  /^phpstan\.neon(?:\.dist)?$/i,
]

const USAGE = [
  'Usage:',
  '  /guard                       show guard mode, unlocked configs, and block count',
  '  /guard allow-once            permit the next single blocked call through',
  '  /guard unlock <path>         unlock a protected config file for this session',
  '  /guard lock <path>           re-lock a previously unlocked config file',
  '  /guard destructive on | off  toggle hard blocking of catastrophic destructive commands',
  '  /guard off | on              pause or resume guard for this session',
].join('\n')

/** Heredoc-aware shell tokenizer splitting simple commands on `;`, `&`, `|`, newlines, parens, backticks. */
export function segments(command: string): string[][] {
  const out: string[][] = []
  let words: string[] = []
  let word = ''
  let inWord = false
  let quote = ''
  const endWord = () => {
    if (inWord) words.push(word)
    word = ''
    inWord = false
  }
  const endSegment = () => {
    endWord()
    if (words.length > 0) out.push(words)
    words = []
  }
  const heredocs: { delimiter: string; stripped: boolean }[] = []
  const skipBodies = (from: number): number => {
    let at = from
    for (const { delimiter, stripped } of heredocs) {
      while (at < command.length) {
        const end = command.indexOf('\n', at)
        const line = command.slice(at, end === -1 ? command.length : end)
        at = end === -1 ? command.length : end + 1
        if ((stripped ? line.replace(/^\t+/, '') : line) === delimiter) break
      }
    }
    heredocs.length = 0
    return at
  }
  for (let i = 0; i < command.length; i++) {
    const c = command[i] ?? ''
    if (quote === '' && c === '<' && command[i + 1] === '<' && command[i + 2] !== '<' && command[i + 2] !== '(') {
      endWord()
      let at = i + 2
      const stripped = command[at] === '-'
      if (stripped) at++
      while (command[at] === ' ' || command[at] === '\t') at++
      let delimiter = ''
      for (; at < command.length; at++) {
        const d = command[at] ?? ''
        if (d === "'" || d === '"' || d === '\\') continue
        if (/[\s;&|()<>]/.test(d)) break
        delimiter += d
      }
      if (delimiter !== '') heredocs.push({ delimiter, stripped })
      i = at - 1
      continue
    }
    if (quote === '' && c === '\n' && heredocs.length > 0) {
      endSegment()
      i = skipBodies(i + 1) - 1
      continue
    }
    if (quote !== '') {
      if (c === quote) quote = ''
      else if (c === '\\' && quote === '"' && i + 1 < command.length) word += command[++i]
      else word += c
    } else if (c === "'" || c === '"') {
      quote = c
      inWord = true
    } else if (c === '\\') {
      if (command[i + 1] === '\n') i++
      else if (i + 1 < command.length) {
        word += command[++i]
        inWord = true
      }
    } else if (';&|\n()`'.includes(c)) {
      endSegment()
    } else if (c === ' ' || c === '\t' || c === '\r') {
      endWord()
    } else {
      word += c
      inWord = true
    }
  }
  endSegment()
  return out
}

export function normalizePath(cwd: string, target: string): string {
  const joined = target.startsWith('/') ? target : `${cwd.replace(/\/$/, '')}/${target}`
  const parts: string[] = []
  for (const part of joined.split('/')) {
    if (part === '' || part === '.') continue
    if (part === '..') parts.pop()
    else parts.push(part)
  }
  return `/${parts.join('/')}`
}

export function isProtectedConfigPath(path: string): boolean {
  const clean = path.replace(/\\/g, '/').replace(/\/+$/, '')
  if (/(?:^|\/)\.githooks(?:\/|$)/.test(clean)) return true
  const base = clean.split('/').pop() ?? ''
  if (PROTECTED_EXACT.has(base)) return true
  return PROTECTED_PATTERNS.some(re => re.test(base))
}

function unwrapCommand(words: string[]): { envVars: string[]; cmd: string; args: string[] } | null {
  const envVars: string[] = []
  let i = 0
  while (i < words.length) {
    const w = words[i] ?? ''
    if (/^[A-Za-z_][A-Za-z0-9_]*=/.test(w)) {
      envVars.push(w)
      i++
      continue
    }
    if (WRAPPERS.has(w)) {
      i++
      if (w === 'env') {
        while (i < words.length && (words[i]?.startsWith('-') || /^[A-Za-z_][A-Za-z0-9_]*=/.test(words[i] ?? ''))) {
          if (/^[A-Za-z_][A-Za-z0-9_]*=/.test(words[i] ?? '')) envVars.push(words[i]!)
          i++
        }
      }
      continue
    }
    break
  }
  const raw = words[i]
  if (raw === undefined) return null
  const cmd = raw.split('/').pop() ?? raw
  return { envVars, cmd, args: words.slice(i + 1) }
}

/** Detects git hook bypasses (`--no-verify`, `core.hooksPath`, `HUSKY=0`, `LEFTHOOK=0`, `OVERCOMMIT_DISABLE=1`). */
export function detectHookBypass(command: string): string | null {
  for (const seg of segments(command)) {
    const parsed = unwrapCommand(seg)
    if (parsed === null) continue
    for (const pair of parsed.envVars) {
      if (/^(?:HUSKY=0|LEFTHOOK=0|OVERCOMMIT_DISABLE=1)$/i.test(pair)) {
        return `environment hook bypass (${pair})`
      }
    }
    if (parsed.cmd !== 'git') continue
    let idx = 0
    while (idx < parsed.args.length) {
      const arg = parsed.args[idx] ?? ''
      if (arg === '-c') {
        const val = parsed.args[idx + 1] ?? ''
        if (/^core\.hookspath=/i.test(val)) return 'git -c core.hooksPath override'
        idx += 2
        continue
      }
      if (arg.startsWith('-c') && /^core\.hookspath=/i.test(arg.slice(2))) {
        return 'git -c core.hooksPath override'
      }
      if (GIT_VALUE_OPTIONS.has(arg)) {
        idx += 2
        continue
      }
      if (arg.startsWith('-')) {
        idx++
        continue
      }
      break
    }
    const sub = parsed.args[idx] ?? ''
    const rest = parsed.args.slice(idx + 1)
    if (sub === 'config' && rest.some(a => /^core\.hookspath$/i.test(a))) {
      return 'git config core.hooksPath mutation'
    }
    if (HOOK_BYPASS_SUBCOMMANDS.has(sub)) {
      for (const a of rest) {
        if (a === '--') break
        if (a === '--no-verify') return `git ${sub} --no-verify`
        if (sub === 'commit' && /^-[A-Za-z]*n[A-Za-z]*$/.test(a)) {
          // Stop checking short flags after a value-taking flag letter (`-m`, `-F`, `-C`, `-c`, `-t`)
          let beforeValue = true
          for (let j = 1; j < a.length; j++) {
            const ch = a[j]
            if (ch === 'n' && beforeValue) return 'git commit -n (--no-verify)'
            if (ch !== undefined && 'mFCct'.includes(ch)) {
              beforeValue = false
              break
            }
          }
        }
      }
    }
  }
  return null
}

/** Extracts protected config paths written or mutated by shell redirects, sed -i, tee, rm, mv, or cp. */
export function bashProtectedConfigTargets(command: string): string[] {
  const hits: string[] = []
  for (const seg of segments(command)) {
    for (let i = 0; i < seg.length; i++) {
      const tok = seg[i] ?? ''
      const redirInline = /^(?:\d*)>>?(.+)$/.exec(tok)
      if (redirInline !== null && !redirInline[1]!.startsWith('&')) {
        if (isProtectedConfigPath(redirInline[1]!)) hits.push(redirInline[1]!)
      } else if (/^(?:\d*)>>?$/.test(tok)) {
        const nextTok = seg[i + 1]
        if (nextTok !== undefined && isProtectedConfigPath(nextTok)) hits.push(nextTok)
      }
    }
    const parsed = unwrapCommand(seg)
    if (parsed === null) continue
    if (parsed.cmd === 'sed' && parsed.args.some(a => a === '-i' || a.startsWith('-i') || a === '--in-place')) {
      for (const a of parsed.args) {
        if (!a.startsWith('-') && isProtectedConfigPath(a)) hits.push(a)
      }
    } else if (parsed.cmd === 'tee' || parsed.cmd === 'rm' || parsed.cmd === 'mv' || parsed.cmd === 'cp') {
      const targets = parsed.cmd === 'cp'
        ? parsed.args.filter(a => !a.startsWith('-')).slice(-1)
        : parsed.args.filter(a => !a.startsWith('-'))
      for (const a of targets) {
        if (isProtectedConfigPath(a)) hits.push(a)
      }
    }
  }
  return [...new Set(hits)]
}

/** Opt-in detector for catastrophic destructive shell commands (heredoc bodies already stripped by segments()). */
export function detectDestructiveCommand(command: string): string | null {
  for (const seg of segments(command)) {
    const parsed = unwrapCommand(seg)
    if (parsed === null) continue
    if (parsed.cmd === 'rm') {
      const flags = parsed.args.filter(a => a.startsWith('-'))
      const targets = parsed.args.filter(a => !a.startsWith('-'))
      const hasRecursive = flags.some(f => f === '--recursive' || /^-[A-Za-z]*[rR]/.test(f))
      const hasForce = flags.some(f => f === '--force' || /^-[A-Za-z]*f/.test(f))
      if (hasRecursive && hasForce) {
        for (const t of targets) {
          if (t === '/' || t === '/*' || t === '~' || t === '~/' || t === '.' || t === './' || t === '..' || t === '$HOME') {
            return `recursive forced delete targeting ${t}`
          }
        }
      }
    }
    if (parsed.cmd === 'git') {
      const subIdx = parsed.args.findIndex((a, i) => !a.startsWith('-') && (i === 0 || !GIT_VALUE_OPTIONS.has(parsed.args[i - 1] ?? '')))
      if (subIdx >= 0) {
        const sub = parsed.args[subIdx]
        const rest = parsed.args.slice(subIdx + 1)
        if (sub === 'reset' && rest.includes('--hard')) return 'git reset --hard'
        if (sub === 'clean' && rest.some(a => a === '--force' || /^-[A-Za-z]*f/.test(a))) return 'git clean -f'
        if (sub === 'push' && rest.some(a => a === '--force' || a === '-f') && !rest.includes('--force-with-lease')) {
          if (rest.some(a => a === 'main' || a === 'master' || a.endsWith(':main') || a.endsWith(':master'))) {
            return 'force push to main/master'
          }
        }
      }
    }
    if (parsed.cmd === 'psql' || parsed.cmd === 'mysql' || parsed.cmd === 'sqlite3') {
      const joined = parsed.args.join(' ')
      if (/\b(?:DROP\s+(?:DATABASE|SCHEMA|TABLE)|TRUNCATE\s+TABLE)\b/i.test(joined)) {
        return `destructive SQL via ${parsed.cmd}`
      }
    }
  }
  return null
}

async function isPerson($: EngineInterface, origin: Pick<PromptOrigin, 'kind'>): Promise<boolean> {
  if (origin.kind === 'composer' || origin.kind === 'bridge') return true
  return origin.kind === 'sdk' && (await $.session.surfaces()).length > 0
}

async function exists($: EngineInterface, absPath: string): Promise<boolean> {
  try {
    await $.fs.stat(absPath)
    return true
  } catch {
    return false
  }
}

async function consumeAllowOnce($: EngineInterface): Promise<boolean> {
  let consumed = false
  await update($, state, s => {
    if (s.allowOnce <= 0) return s
    consumed = true
    return { ...s, allowOnce: s.allowOnce - 1 }
  })
  return consumed
}

async function recordBlock($: EngineInterface): Promise<void> {
  await update($, state, s => ({ ...s, blockedCount: s.blockedCount + 1 }))
}

function showStatus($: EngineInterface, s: GuardState) {
  if (!s.isOn) {
    $.ui.status('guard off')
    return
  }
  const bits = ['guard']
  if (s.isDestructiveBlocked) bits.push('strict')
  if (s.blockedCount > 0) bits.push(`${s.blockedCount} blocked`)
  $.ui.status(bits.join(' · '))
}

export const register: Register = on => {
  let cwd = '/'

  on('session.start', async ($, e, next) => {
    cwd = e.cwd
    await $.command.register({
      name: 'guard',
      description: 'Block git hook bypasses, shield existing linter/typecheck configs, and optionally stop destructive commands',
      argumentHint: 'allow-once | unlock <path> | lock <path> | destructive on|off | on|off',
      immediate: true,
    })
    showStatus($, await read($, state))
    return next(e)
  })

  on('tool.call', async ($, e, next) => {
    const s = await read($, state)
    if (!s.isOn) return next(e)
    cwd = await $.session.cwd().then(c => (typeof c === 'string' && c !== '' ? c : cwd), () => cwd)

    // 1. Write-tool protection of existing linter / formatter / typecheck configs
    if (WRITE_TOOLS.has(String(e.tool))) {
      const input = e as { file_path?: unknown; notebook_path?: unknown }
      const rawPath = typeof input.file_path === 'string' ? input.file_path
        : typeof input.notebook_path === 'string' ? input.notebook_path
        : null
      if (rawPath !== null && isProtectedConfigPath(rawPath)) {
        const abs = normalizePath(cwd, rawPath)
        const isUnlocked = s.unlocked.includes(abs) || s.unlocked.includes(rawPath)
        if (!isUnlocked && (await exists($, abs))) {
          if (await consumeAllowOnce($)) return next(e)
          await recordBlock($)
          showStatus($, await read($, state))
          // Deliberately omits slash-command names so model-visible denials never leak bypass hints.
          return {
            deny: `guard: refused edit to existing quality-gate config "${rawPath}". Fix the code so the check passes instead of relaxing the config, or ask the person to override.`,
          }
        }
      }
      return next(e)
    }

    // 2. Bash command guardrails: hook bypasses, config writes, and opt-in destructive ops
    if (e.tool === 'Bash') {
      const command = typeof (e as { command?: unknown }).command === 'string'
        ? (e as { command: string }).command
        : ''
      const bypass = detectHookBypass(command)
      if (bypass !== null) {
        if (await consumeAllowOnce($)) return next(e)
        await recordBlock($)
        showStatus($, await read($, state))
        return {
          deny: `guard: refused ${bypass}. Resolve the hook failure directly instead of bypassing it, or ask the person to override.`,
        }
      }

      const configTargets = bashProtectedConfigTargets(command)
      for (const rawTarget of configTargets) {
        const abs = normalizePath(cwd, rawTarget)
        const isUnlocked = s.unlocked.includes(abs) || s.unlocked.includes(rawTarget)
        if (!isUnlocked && (await exists($, abs))) {
          if (await consumeAllowOnce($)) return next(e)
          await recordBlock($)
          showStatus($, await read($, state))
          return {
            deny: `guard: refused shell mutation of existing quality-gate config "${rawTarget}". Fix the code rather than weakening the check, or ask the person to override.`,
          }
        }
      }

      if (s.isDestructiveBlocked) {
        const destructive = detectDestructiveCommand(command)
        if (destructive !== null) {
          if (await consumeAllowOnce($)) return next(e)
          await recordBlock($)
          showStatus($, await read($, state))
          return {
            deny: `guard: refused destructive command (${destructive}). Confirm a reversible path or ask the person to run or override it.`,
          }
        }
      }
    }

    return next(e)
  }).catch(($, e, next) => (next.called ? next(e) : { deny: 'guard: guardrail check errored; refusing guarded call.' }))

  on('command.run', { command: 'guard' }, async ($, e) => {
    cwd = await $.session.cwd().then(c => (typeof c === 'string' && c !== '' ? c : cwd), () => cwd)
    const args = e.args.trim()
    const current = await read($, state)
    if (args === '') {
      const lines = [
        `guard: ${current.isOn ? 'on' : 'off'} | destructive hard block: ${current.isDestructiveBlocked ? 'on' : 'off'}`,
        `allow-once tokens: ${current.allowOnce} | blocked this session: ${current.blockedCount}`,
        `unlocked configs: ${current.unlocked.length === 0 ? '(none)' : current.unlocked.join(', ')}`,
        '',
        USAGE,
      ]
      return { text: lines.join('\n') }
    }
    if (!(await isPerson($, e.origin))) {
      return { text: 'guard: only the person typing /guard directly can unlock configs, allow-once, or change guard mode.' }
    }

    const parts = args.split(/\s+/)
    const verb = (parts[0] ?? '').toLowerCase()
    const rest = args.slice(verb.length).trim()

    if (verb === 'allow-once') {
      const nextState = await update($, state, s => ({ ...s, allowOnce: s.allowOnce + 1 }))
      showStatus($, nextState)
      return { text: `guard: 1 one-shot allowance granted (${nextState.allowOnce} queued). The next blocked call will pass once.` }
    }
    if (verb === 'unlock') {
      if (rest === '') return { text: 'guard: name the config path to unlock, e.g. /guard unlock eslint.config.js' }
      const abs = normalizePath(cwd, rest)
      const nextState = await update($, state, s => ({
        ...s,
        unlocked: s.unlocked.includes(abs) ? s.unlocked : [...s.unlocked, abs],
      }))
      showStatus($, nextState)
      return { text: `guard: unlocked ${rest} for this session.` }
    }
    if (verb === 'lock') {
      if (rest === '') return { text: 'guard: name the config path to re-lock.' }
      const abs = normalizePath(cwd, rest)
      const nextState = await update($, state, s => ({
        ...s,
        unlocked: s.unlocked.filter(p => p !== abs && p !== rest),
      }))
      showStatus($, nextState)
      return { text: `guard: re-locked ${rest}.` }
    }
    if (verb === 'destructive') {
      const mode = rest.toLowerCase()
      if (mode !== 'on' && mode !== 'off') return { text: 'guard: use /guard destructive on or /guard destructive off.' }
      const nextState = await update($, state, s => ({ ...s, isDestructiveBlocked: mode === 'on' }))
      showStatus($, nextState)
      return { text: `guard: destructive command hard block is now ${mode}.` }
    }
    if (verb === 'off' || verb === 'on') {
      const nextState = await update($, state, s => ({ ...s, isOn: verb === 'on' }))
      showStatus($, nextState)
      return { text: `guard: switched ${verb} for this session.` }
    }
    return { text: USAGE }
  })
}
