// The open tabs of this browser share the key, so that a new tab shows messages without another
// question. A channel only reaches pages of the same address, and stores nothing.

type Message = { type: "ask"; userId: string } | { type: "key"; userId: string; key: string };

type Handlers = {
  /** The key for a new tab, when this one has it. */
  onAsk: (userId: string) => string | undefined;
  onKey: (userId: string, key: string) => void;
};

/** How long a new tab waits for the others. */
const ANSWER_MS = 300;

const channel = new BroadcastChannel("neighborhood.vault");

export function announce(message: Message): void {
  channel.postMessage(message);
}

export function listen({ onAsk, onKey }: Handlers): void {
  channel.addEventListener("message", ({ data }: MessageEvent<Message>) => {
    if (data.type === "ask") {
      const key = onAsk(data.userId);
      if (key) {
        announce({ type: "key", userId: data.userId, key });
      }
    } else {
      onKey(data.userId, data.key);
    }
  });
}

/** Asks the other tabs for the key of an account. */
export function askForKey(userId: string): Promise<string | undefined> {
  return new Promise((resolve) => {
    const finish = (key?: string) => {
      clearTimeout(timer);
      channel.removeEventListener("message", onMessage);
      resolve(key);
    };
    const onMessage = ({ data }: MessageEvent<Message>) => {
      if (data.type === "key" && data.userId === userId) {
        finish(data.key);
      }
    };
    const timer = setTimeout(finish, ANSWER_MS);
    channel.addEventListener("message", onMessage);
    announce({ type: "ask", userId });
  });
}
