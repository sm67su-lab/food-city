const WS_BASE_URL = import.meta.env.VITE_WS_BASE_URL || 'ws://localhost:8080/ws'

export class OrderWebSocket {
  private ws: WebSocket | null = null
  private orderId: string
  private reconnectAttempts = 0
  private maxReconnectAttempts = 5
  private messageHandlers: Map<string, ((data: any) => void)[]> = new Map()

  constructor(orderId: string) { this.orderId = orderId }

  connect() {
    try {
      const wsUrl = `${WS_BASE_URL}/orders/${this.orderId}`
      this.ws = new WebSocket(wsUrl)

      this.ws.onopen = () => { this.reconnectAttempts = 0; }
      this.ws.onmessage = (event) => {
        try { const msg = JSON.parse(event.data); this.handleMessage(msg); } catch (e) { console.error('WS parse error:', e) }
      }
      this.ws.onclose = () => { this.attemptReconnect() }
      this.ws.onerror = (error) => { console.error('WS error:', error) }
    } catch (error) { console.error('WS connect error:', error); this.attemptReconnect() }
  }

  private handleMessage(message: any) {
    const handlers = this.messageHandlers.get(message.type) || []
    handlers.forEach((h) => h(message))
  }

  private attemptReconnect() {
    if (this.reconnectAttempts >= this.maxReconnectAttempts) return
    this.reconnectAttempts++
    setTimeout(() => this.connect(), Math.min(1000 * 2 ** this.reconnectAttempts, 30000))
  }

  on(event: string, handler: (data: any) => void) {
    const handlers = this.messageHandlers.get(event) || []
    handlers.push(handler)
    this.messageHandlers.set(event, handlers)
  }

  send(data: any) { if (this.ws?.readyState === WebSocket.OPEN) this.ws.send(JSON.stringify(data)) }
  disconnect() { if (this.ws) { this.ws.close(); this.ws = null; } this.messageHandlers.clear() }
}
