export type GuardState = {
  isOn: boolean
  isDestructiveBlocked: boolean
  allowOnce: number
  unlocked: string[]
  blockedCount: number
}

declare module 'claude-code' {
  interface PluginState {
    guard: {
      state: Shaped<GuardState>
    }
  }
}
