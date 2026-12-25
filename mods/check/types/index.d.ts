export type CheckState = {
  isOn: boolean
  customCommand: string | null
  dirtyFiles: string[]
  retriedThisCycle: boolean
  lastResult: {
    command: string
    exitCode: number
    at: number
    summary: string
  } | null
}

declare module 'claude-code' {
  interface PluginState {
    check: {
      state: Shaped<CheckState>
    }
  }
}
