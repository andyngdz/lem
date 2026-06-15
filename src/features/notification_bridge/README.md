# Notification Bridge

TypeScript source for the JavaScript injected into the Messenger webview.

Build with:

```bash
npm run build:bridge
```

The compiled artifact in `dist/notification_bridge.js` is checked in because the
Rust binary includes it at compile time.
