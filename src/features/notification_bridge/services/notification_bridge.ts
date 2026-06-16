const GRANTED_PERMISSION: NotificationPermission = "granted";
const EMPTY_TEXT = "";
const MESSENGER_APP_STYLE_ELEMENT_ID = "messenger-desktop-app-styles";
const APP_STYLES_CSS = `
*::-webkit-scrollbar {
  display: none !important;
}

* {
  scrollbar-width: none !important;
}
`;

const isPostMessageCallback = (
  callback: unknown,
): callback is NonNullable<IMessengerIpc["postMessage"]> => {
  return callback instanceof Function;
};

const postBridgePayload = (payload: IBridgeNotificationPayload) => {
  const bridgeIpc = window.ipc;

  if (!bridgeIpc) {
    return;
  }

  const postMessage = bridgeIpc.postMessage;

  if (!isPostMessageCallback(postMessage)) {
    return;
  }

  postMessage(JSON.stringify(payload));
};

const installAppStyles = () => {
  if (document.getElementById(MESSENGER_APP_STYLE_ELEMENT_ID)) {
    return;
  }

  const styleHost = document.head || document.documentElement || document.body;

  if (!styleHost) {
    return;
  }

  const styleElement = document.createElement("style");
  styleElement.id = MESSENGER_APP_STYLE_ELEMENT_ID;
  styleElement.textContent = APP_STYLES_CSS;
  styleHost.appendChild(styleElement);
};

const scheduleAppStyles = () => {
  installAppStyles();
  document.addEventListener("DOMContentLoaded", installAppStyles);
};

const installMessengerNotificationBridge = () => {
  scheduleAppStyles();

  if (window.__messengerNotificationBridgeInstalled) {
    return;
  }

  const textValue = (value: unknown) => {
    return String(value ?? EMPTY_TEXT);
  };

  const optionalTextValue = (value: unknown) => {
    const notificationText = textValue(value);

    if (!notificationText) {
      return;
    }

    return notificationText;
  };

  const buildNotificationPayload = (title: string, options: NotificationOptions) => {
    const body = optionalTextValue(options.body);

    return {
      type: TBridgeMessageType.Notification,
      title,
      ...(body && { body }),
    } satisfies IBridgeNotificationPayload;
  };

  const postNotification = (title: string, options: NotificationOptions) => {
    postBridgePayload(buildNotificationPayload(title, options));
  };

  const requestPermission = (callback?: NotificationPermissionCallback) => {
    const permissionResult = Promise.resolve(GRANTED_PERMISSION);

    if (callback) {
      permissionResult.then(callback);
    }

    return permissionResult;
  };

  Object.defineProperty(window, "__messengerNotificationBridgeInstalled", {
    configurable: false,
    value: true,
    writable: false,
  });

  const OriginalNotification = window.Notification;
  const MessengerNotification = function MessengerNotification(
    this: IMessengerNotificationInstance,
    title: string,
    options: NotificationOptions = {},
  ) {
    const notificationTitle = textValue(title);

    postNotification(notificationTitle, options);

    this.title = notificationTitle;
    this.body = textValue(options.body);
    this.tag = textValue(options.tag);
    this.icon = textValue(options.icon);
    this.data = options.data;
    this.requireInteraction = Boolean(options.requireInteraction);
    this.silent = Boolean(options.silent);
  };

  if (OriginalNotification) {
    MessengerNotification.prototype = Object.create(OriginalNotification.prototype);
  }

  Object.defineProperty(MessengerNotification.prototype, "constructor", {
    configurable: true,
    value: MessengerNotification,
    writable: true,
  });

  MessengerNotification.prototype.close = () => {};

  Object.defineProperty(MessengerNotification, "requestPermission", {
    configurable: true,
    value: requestPermission,
    writable: true,
  });

  Object.defineProperty(MessengerNotification, "permission", {
    configurable: true,
    get: () => GRANTED_PERMISSION,
  });

  Object.defineProperty(window, "Notification", {
    configurable: true,
    value: MessengerNotification,
    writable: true,
  });
};

installMessengerNotificationBridge();
