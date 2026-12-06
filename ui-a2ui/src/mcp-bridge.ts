export interface HostContext {
  theme?: 'light' | 'dark';
  displayMode?: 'inline' | 'fullscreen';
}

export interface ToolResultNotification {
  structuredContent?: Record<string, unknown>;
  _meta?: {
    structuredData?: Record<string, unknown>;
    [key: string]: unknown;
  };
  content?: Array<{ type: string; text?: string; [key: string]: unknown }>;
  isError?: boolean;
}

export interface McpBridgeCallbacks {
  onToolResult: (payload: ToolResultNotification) => void;
  onHostContextChanged: (ctx: HostContext) => void;
  onToolInput?: (args: Record<string, unknown>) => void;
}

interface PendingRpc {
  resolve: (value: unknown) => void;
  reject: (reason: Error) => void;
}

const PROTOCOL_VERSION = '2026-01-26';
const APP_INFO = { name: 'meteo-a2ui-host', version: '0.1.0' };

export class McpAppsBridge {
  private nextId = 1;
  private pending = new Map<number, PendingRpc>();
  private connected = false;
  private resizeObserver?: ResizeObserver;

  constructor(private readonly callbacks: McpBridgeCallbacks) {}

  get isConnected(): boolean {
    return this.connected;
  }

  private post(message: Record<string, unknown>): void {
    if (window.parent && window.parent !== window) {
      window.parent.postMessage(message, '*');
    }
  }

  sendNotification(method: string, params: Record<string, unknown>): void {
    this.post({ jsonrpc: '2.0', method, params });
  }

  sendRequest<T = unknown>(method: string, params: Record<string, unknown>): Promise<T> {
    const id = this.nextId++;
    return new Promise<T>((resolve, reject) => {
      if (!window.parent || window.parent === window) {
        reject(new Error('No MCP Apps parent host'));
        return;
      }
      const timer = window.setTimeout(() => {
        if (this.pending.delete(id)) {
          reject(new Error(`Timed out waiting for ${method}`));
        }
      }, 20000);

      this.pending.set(id, {
        resolve: (val) => {
          window.clearTimeout(timer);
          resolve(val as T);
        },
        reject: (err) => {
          window.clearTimeout(timer);
          reject(err);
        },
      });
      this.post({ jsonrpc: '2.0', id, method, params });
    });
  }

  async callTool<T = ToolResultNotification>(
    name: string,
    args: Record<string, unknown>,
  ): Promise<T> {
    return this.sendRequest<T>('tools/call', { name, arguments: args });
  }

  async requestDisplayMode(mode: 'inline' | 'fullscreen'): Promise<'inline' | 'fullscreen' | undefined> {
    try {
      const res = await this.sendRequest<{ mode?: 'inline' | 'fullscreen' }>(
        'ui/request-display-mode',
        { mode },
      );
      return res?.mode;
    } catch {
      return undefined;
    }
  }

  async openLink(url: string): Promise<void> {
    if (this.connected) {
      try {
        await this.sendRequest('ui/open-link', { url });
        return;
      } catch {
        // Fall through to window.open if host does not handle ui/open-link
      }
    }
    window.open(url, '_blank', 'noopener,noreferrer');
  }

  start(): () => void {
    const onMessage = (event: MessageEvent) => {
      const msg = event.data;
      if (!msg || typeof msg !== 'object' || msg.jsonrpc !== '2.0') return;

      if (msg.id !== undefined && (msg.result !== undefined || msg.error !== undefined)) {
        const entry = this.pending.get(msg.id as number);
        if (entry) {
          this.pending.delete(msg.id as number);
          if (msg.error) {
            entry.reject(new Error(String(msg.error?.message || 'RPC error')));
          } else {
            entry.resolve(msg.result);
          }
        }
        return;
      }

      if (msg.method === 'ui/notifications/tool-result') {
        this.callbacks.onToolResult((msg.params ?? {}) as ToolResultNotification);
      } else if (msg.method === 'ui/notifications/host-context-changed') {
        this.callbacks.onHostContextChanged((msg.params ?? {}) as HostContext);
      } else if (msg.method === 'ui/notifications/tool-input') {
        const args = msg.params?.arguments;
        if (args && typeof args === 'object') {
          this.callbacks.onToolInput?.(args as Record<string, unknown>);
        }
      }
    };

    window.addEventListener('message', onMessage);
    void this.initialize();

    if (typeof ResizeObserver !== 'undefined') {
      let lastW = 0;
      let lastH = 0;
      this.resizeObserver = new ResizeObserver(() => {
        const width = Math.ceil(document.documentElement.scrollWidth);
        const height = Math.ceil(document.documentElement.scrollHeight);
        if (width !== lastW || height !== lastH) {
          lastW = width;
          lastH = height;
          this.sendNotification('ui/notifications/size-changed', { width, height });
        }
      });
      this.resizeObserver.observe(document.documentElement);
    }

    return () => {
      window.removeEventListener('message', onMessage);
      this.resizeObserver?.disconnect();
    };
  }

  private async initialize(): Promise<void> {
    try {
      const res = await this.sendRequest<{ hostContext?: HostContext }>('ui/initialize', {
        appInfo: APP_INFO,
        appCapabilities: {},
        protocolVersion: PROTOCOL_VERSION,
      });
      this.connected = true;
      if (res?.hostContext) {
        this.callbacks.onHostContextChanged(res.hostContext);
      }
      this.sendNotification('ui/notifications/initialized', {});
    } catch {
      this.connected = false;
    }
  }
}
