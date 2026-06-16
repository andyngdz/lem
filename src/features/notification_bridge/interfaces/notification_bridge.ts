enum TBridgeMessageType {
  Notification = "notification",
}

interface ILemIpc {
  postMessage?: ValueChanged<string>;
}

interface Window {
  __lemNotificationBridgeInstalled?: boolean;
  ipc?: ILemIpc;
}

interface IBridgeNotificationPayload {
  type: TBridgeMessageType;
  title: string;
  body?: string;
}

interface ILemNotificationInstance {
  title: string;
  body: string;
  tag: string;
  icon: string;
  data: unknown;
  requireInteraction: boolean;
  silent: boolean;
  close: () => void;
}
