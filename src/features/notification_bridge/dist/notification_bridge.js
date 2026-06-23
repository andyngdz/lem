"use strict";
var TBridgeMessageType;
(function (TBridgeMessageType) {
    TBridgeMessageType["Notification"] = "notification";
})(TBridgeMessageType || (TBridgeMessageType = {}));
const GRANTED_PERMISSION = "granted";
const EMPTY_TEXT = "";
const LEM_STYLE_ELEMENT_ID = "lem-styles";
const APP_STYLES_CSS = `
*::-webkit-scrollbar {
  display: none !important;
}

* {
  scrollbar-width: none !important;
}
`;
const isPostMessageCallback = (callback) => {
    return callback instanceof Function;
};
const isShowNotificationCallback = (callback) => {
    return callback instanceof Function;
};
const postBridgePayload = (payload) => {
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
    if (document.getElementById(LEM_STYLE_ELEMENT_ID)) {
        return;
    }
    const styleHost = document.head || document.documentElement || document.body;
    if (!styleHost) {
        return;
    }
    const styleElement = document.createElement("style");
    styleElement.id = LEM_STYLE_ELEMENT_ID;
    styleElement.textContent = APP_STYLES_CSS;
    styleHost.appendChild(styleElement);
};
const scheduleAppStyles = () => {
    installAppStyles();
    document.addEventListener("DOMContentLoaded", installAppStyles);
};
const installLemNotificationBridge = () => {
    scheduleAppStyles();
    if (window.__lemNotificationBridgeInstalled) {
        return;
    }
    const textValue = (value) => {
        return String(value ?? EMPTY_TEXT);
    };
    const optionalTextValue = (value) => {
        const notificationText = textValue(value);
        if (!notificationText) {
            return;
        }
        return notificationText;
    };
    const buildNotificationPayload = (title, options) => {
        const body = optionalTextValue(options.body);
        return {
            type: TBridgeMessageType.Notification,
            title,
            ...(body && { body }),
        };
    };
    const postNotification = (title, options) => {
        postBridgePayload(buildNotificationPayload(title, options));
    };
    const requestPermission = (callback) => {
        const permissionResult = Promise.resolve(GRANTED_PERMISSION);
        if (callback) {
            permissionResult.then(callback);
        }
        return permissionResult;
    };
    const installServiceWorkerNotificationBridge = () => {
        const registrationConstructor = window.ServiceWorkerRegistration;
        if (!registrationConstructor) {
            return;
        }
        const registrationPrototype = registrationConstructor.prototype;
        const showNotification = registrationPrototype.showNotification;
        if (!isShowNotificationCallback(showNotification)) {
            return;
        }
        Object.defineProperty(registrationPrototype, "showNotification", {
            configurable: true,
            value: (title, options = {}) => {
                postNotification(textValue(title), options);
                return Promise.resolve();
            },
            writable: true,
        });
    };
    Object.defineProperty(window, "__lemNotificationBridgeInstalled", {
        configurable: false,
        value: true,
        writable: false,
    });
    const LemNotification = function LemNotification(title, options = {}) {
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
    Object.defineProperty(LemNotification.prototype, "constructor", {
        configurable: true,
        value: LemNotification,
        writable: true,
    });
    LemNotification.prototype.close = () => { };
    Object.defineProperty(LemNotification, "requestPermission", {
        configurable: true,
        value: requestPermission,
        writable: true,
    });
    Object.defineProperty(LemNotification, "permission", {
        configurable: true,
        get: () => GRANTED_PERMISSION,
    });
    Object.defineProperty(window, "Notification", {
        configurable: true,
        value: LemNotification,
        writable: true,
    });
    installServiceWorkerNotificationBridge();
};
installLemNotificationBridge();
