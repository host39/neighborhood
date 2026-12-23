// The part of the service worker (`pwa/worker.js`) that shows a notification while the app is
// closed. The push says that somebody is at the gate and nothing about the visitor
// (docs/adr/007-live-news-and-push.md).

self.addEventListener("push", (event) => {
  event.waitUntil(
    self.registration.showNotification("Somebody Is at the Gate", {
      body: "Open Neighborhood to let them in or turn them away.",
      icon: "/android-chrome-192.png",
      tag: "visitor_request",
      renotify: true,
    })
  );
});

self.addEventListener("notificationclick", (event) => {
  event.notification.close();
  event.waitUntil(
    self.clients.matchAll({ type: "window", includeUncontrolled: true }).then(async (windows) => {
      const [open] = windows;
      if (open) {
        await open.focus();
        return;
      }
      await self.clients.openWindow("/");
    })
  );
});
