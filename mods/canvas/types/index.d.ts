export type CanvasSession = {
  mode: 'plan' | 'ui'
  file: string
  stateFile: string
  url: string
  startedAt: number
}

declare module 'claude-code' {
  interface PluginState {
    canvas: {
      session: Shaped<CanvasSession | null>
      deliveredThisStop: boolean
    }
  }
}
