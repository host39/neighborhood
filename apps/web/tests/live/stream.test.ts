import { expect, test } from "@rstest/core";
import { readEvents } from "@web/live/stream";

async function read(...chunks: string[]): Promise<string[]> {
  const bytes = new TextEncoder();
  const body = new ReadableStream({
    start(controller) {
      for (const chunk of chunks) {
        controller.enqueue(bytes.encode(chunk));
      }
      controller.close();
    },
  });
  const found: string[] = [];
  for await (const data of readEvents(new Response(body))) {
    found.push(data);
  }
  return found;
}

test("puts events together that arrive in pieces", async () => {
  expect(await read('data: {"a"', ":1}\n", '\ndata: {"b":2}\n\ndata: {"c"')).toEqual([
    '{"a":1}',
    '{"b":2}',
  ]);
});

test("skips the comments that keep the stream open", async () => {
  expect(await read(":\n\n", "event: news\r\ndata: 1\r\n\r\n")).toEqual(["1"]);
});
