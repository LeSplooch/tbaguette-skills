import { expect, mock, test } from 'claude-code/testing'
import type { On } from 'claude-code'

const PERSON = { kind: 'composer' } as const
const MODEL_ORIGIN = { kind: 'plugin' } as const
const PRESENTATION = { isFullscreen: false, columns: 100 }

function engine(
  on: On,
  opts: {
    pendingItems?: { id: number; verdict: string; summary: string; annotations?: { selector: string; quote: string; comment: string }[] }[]
    failConfirm?: boolean
  } = {},
) {
  const calls: string[][] = []
  const toasts: string[] = []
  let items = [...(opts.pendingItems ?? [])]
  mock.clock(on, { now: 2_000_000 })
  on('command.register', () => ({ value: { command: 'canvas' } }))
  on('session.start', (_, e) => ({ cwd: e.cwd }))
  on('session.cwd', () => ({ value: '/work' }))
  on('session.surfaces', () => ({ value: ['terminal'] }))
  on('fs.stat', (_, e) => {
    if (e.path === '/work/site/atelier') return { value: { size: 100, mtimeMs: 1, realPath: e.path } }
    throw new Error('ENOENT')
  })
  on('process.run', (_, e) => {
    const argv = [...e.argv]
    calls.push(argv)
    if (argv[2] === 'plan' || argv[2] === 'ui') {
      return {
        value: {
          exitCode: 0,
          stdout: JSON.stringify({
            mode: argv[2],
            url: 'http://127.0.0.1:43210/',
            stateFile: `/home/user/.local/state/atelier/canvas-${argv[2]}.json`,
            detached: true,
          }),
          stderr: '',
        },
      }
    }
    if (argv.includes('--take')) {
      return { value: { exitCode: 0, stdout: JSON.stringify({ claimId: 'c', items }), stderr: '' } }
    }
    if (argv.includes('--confirm')) {
      if (opts.failConfirm) {
        return { value: { exitCode: 2, stdout: '', stderr: 'confirm failed' } }
      }
      items = []
      return { value: { exitCode: 0, stdout: JSON.stringify({ confirmed: 1 }), stderr: '' } }
    }
    if (argv.includes('--abort')) {
      return { value: { exitCode: 0, stdout: JSON.stringify({ aborted: 1 }), stderr: '' } }
    }
    if (argv[2] === 'end') {
      return { value: { exitCode: 0, stdout: JSON.stringify({ stopped: true }), stderr: '' } }
    }
    return { value: { exitCode: 0, stdout: '{}', stderr: '' } }
  })
  on('prompt.submit', (_, e) => ({ text: e.text }))
  on('classic.Stop', () => ({}))
  on('ui.status', () => ({ value: undefined }))
  on('ui.toast', (_, e) => {
    toasts.push(e.text)
    return { value: undefined }
  })
  return { calls, toasts }
}

async function start($: any) {
  await $.session.start({ cwd: '/work', surface: 'terminal', isInteractive: true })
}

test('opens detached Plan/UI Canvas using private XDG stateFile and closes prior session on relaunch', async ($, on) => {
  const env = engine(on)
  await start($)

  const denied = await $.command.run({ command: 'canvas', args: 'plan plan.md', origin: MODEL_ORIGIN, presentation: PRESENTATION })
  expect(denied.text).toContain('only the person')

  const opened = await $.command.run({ command: 'canvas', args: 'plan docs/plan.md', origin: PERSON, presentation: PRESENTATION })
  expect(opened.text).toContain('canvas (plan) opened')
  expect(opened.text).toContain('http://127.0.0.1:43210/')

  const launchCall = env.calls.find(c => c[2] === 'plan')!
  expect(launchCall).toContain('--detach')
  expect(launchCall).not.toContain('--state-file')

  // Relaunching a second canvas closes the previous server first.
  await $.command.run({ command: 'canvas', args: 'ui mockup.html', origin: PERSON, presentation: PRESENTATION })
  expect(env.calls.some(c => c[2] === 'end')).toBe(true)

  const status = await $.command.run({ command: 'canvas', args: 'status', origin: PERSON, presentation: PRESENTATION })
  expect(status.text).toContain('mockup.html')

  const closed = await $.command.run({ command: 'canvas', args: 'close', origin: PERSON, presentation: PRESENTATION })
  expect(closed.text).toContain('closed ui session')
})

test('Stop backstop delivers pending canvas feedback via two-phase take+confirm once per turn', async ($, on) => {
  const env = engine(on, {
    pendingItems: [
      {
        id: 1,
        verdict: 'request_changes',
        summary: 'Tighten error handling',
        annotations: [{ selector: 'h2[0]', quote: 'Rollback', comment: 'Add step 3' }],
      },
    ],
  })
  await start($)
  await $.command.run({ command: 'canvas', args: 'ui mockup.html', origin: PERSON, presentation: PRESENTATION })

  const stop1 = await $.classic.Stop({})
  expect(stop1.block).toContain('request_changes')
  expect(stop1.block).toContain('Tighten error handling')
  expect(stop1.block).toContain('Add step 3')
  expect(env.calls.some(c => c.includes('--take'))).toBe(true)
  expect(env.calls.some(c => c.includes('--confirm'))).toBe(true)

  // Second stop in same cycle never loops
  const stop2 = await $.classic.Stop({ stop_hook_active: true })
  expect(stop2.block).toBeUndefined()
})

test('Stop backstop aborts claim when --confirm exits non-zero so feedback is never lost', async ($, on) => {
  const env = engine(on, {
    pendingItems: [{ id: 2, verdict: 'approve', summary: 'Ship it' }],
    failConfirm: true,
  })
  await start($)
  await $.command.run({ command: 'canvas', args: 'plan docs/plan.md', origin: PERSON, presentation: PRESENTATION })

  const stop1 = await $.classic.Stop({})
  expect(stop1.block).toBeUndefined()
  expect(env.calls.some(c => c.includes('--confirm'))).toBe(true)
  expect(env.calls.some(c => c.includes('--abort'))).toBe(true)
})
