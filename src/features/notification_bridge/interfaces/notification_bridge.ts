enum TBridgeMessageType {
  Notification = "notification",
}

interface IMessengerIpc {
  postMessage?: ValueChanged<string>;
}

interface Window {
  __messengerNotificationBridgeInstalled?: boolean;
  ipc?: IMessengerIpc;
}

interface IBridgeNotificationPayload {
  type: TBridgeMessageType;
  title: string;
  body?: string;
}

interface IMessengerNotificationInstance {
  title: string;
  body: string;
  tag: string;
  icon: string;
  data: unknown;
  requireInteraction: boolean;
  silent: boolean;
  close: () => void;
}
