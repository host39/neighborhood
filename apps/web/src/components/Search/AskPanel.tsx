import type { AnswerTableResponse } from "@neighborhood/contracts";
import Button from "@web/components/Button/Button";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { Loading } from "@web/components/Lists/Loading";
import { Notice } from "@web/components/Notice/Notice";
import type { Assistant } from "@web/components/Search/useAssistant";
import { type FC, useEffect, useRef, useState } from "react";

const EXAMPLES = [
  "Which homes were late with three bills or more this year?",
  "What are the oldest tickets that are still open?",
  "Which amenities are booked this week?",
];

const NUMBER = /^[\d.,]+( [A-Z]{3})?$/;

const Table: FC<{ table: AnswerTableResponse }> = ({ table: { columns, rows } }) => {
  // Numbers line up on the right when the whole column has them.
  const isNumeric = columns.map((_, at) => rows.every((row) => NUMBER.test(row[at] ?? "")));
  const side = (at: number) => (isNumeric[at] ? "text-right tabular-nums" : "text-left");
  return (
    <div className="overflow-x-auto">
      <table className="w-full text-[13px]">
        <thead>
          <tr className="border-b border-line text-xs text-muted">
            {columns.map((column, at) => (
              // biome-ignore lint/suspicious/noArrayIndexKey: columns never move.
              <th key={at} scope="col" className={`px-2 py-1.5 font-semibold ${side(at)}`}>
                {column}
              </th>
            ))}
          </tr>
        </thead>
        <tbody className="divide-y divide-line">
          {rows.map((row, line) => (
            // biome-ignore lint/suspicious/noArrayIndexKey: rows never move.
            <tr key={line}>
              {row.map((cell, at) => (
                // biome-ignore lint/suspicious/noArrayIndexKey: cells never move.
                <td key={at} className={`px-2 py-2 break-words ${side(at)}`}>
                  {cell}
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
};

/** Questions in plain words. Answers are shown as text, whatever the model wrote. */
export const AskPanel: FC<{ assistant: Assistant }> = ({ assistant }) => {
  const { turns, isRunning, error, ask, startOver } = assistant;
  const [question, setQuestion] = useState("");
  const end = useRef<HTMLDivElement>(null);

  // biome-ignore lint/correctness/useExhaustiveDependencies: every new turn scrolls to the end.
  useEffect(() => {
    end.current?.scrollIntoView({ block: "nearest" });
  }, [turns]);

  const send = async (text: string) => {
    setQuestion("");
    if (!(await ask(text))) {
      setQuestion(text);
    }
  };

  return (
    <>
      <div className="min-h-0 flex-1 overflow-y-auto px-4 py-3" aria-live="polite">
        {turns.length === 0 && (
          <>
            <p className="mb-3 text-[13px] text-muted">
              Ask about homes, bills, tickets, the gate, amenities and posts. The AI model this
              server uses gets the records it looks up. It cannot read messages or change anything,
              and it can be wrong.
            </p>
            <div className="flex flex-col items-start gap-2">
              {EXAMPLES.map((example) => (
                <button
                  key={example}
                  type="button"
                  className="rounded-md border border-line px-3 py-2 text-left text-[13px] hover:bg-hover"
                  onClick={() => send(example)}
                >
                  {example}
                </button>
              ))}
            </div>
          </>
        )}
        {turns.map(({ question: asked, answer }, at) => (
          // biome-ignore lint/suspicious/noArrayIndexKey: turns are only added at the end.
          <div key={at} className="mb-4 flex flex-col gap-3">
            <p className="ml-auto max-w-[85%] rounded-xl bg-side px-3 py-2 break-words whitespace-pre-wrap">
              {asked}
            </p>
            {answer ? (
              <>
                <p className="break-words whitespace-pre-wrap">{answer.text}</p>
                {answer.tables.map((table, index) => (
                  // biome-ignore lint/suspicious/noArrayIndexKey: tables never move.
                  <Table key={index} table={table} />
                ))}
              </>
            ) : (
              <Loading />
            )}
          </div>
        ))}
        {error && <Notice tone="error">{error}</Notice>}
        <div ref={end} />
      </div>
      <form
        className="flex items-center gap-2 border-t border-line p-3"
        onSubmit={(event) => {
          event.preventDefault();
          if (question.trim() && !isRunning) {
            send(question.trim());
          }
        }}
      >
        {turns.length > 0 && (
          <Button variant="secondary" disabled={isRunning} onClick={startOver}>
            Start Over
          </Button>
        )}
        <input
          aria-label="Question"
          placeholder="Ask a question"
          data-focus
          maxLength={4000}
          className="field-input min-w-0 flex-1"
          value={question}
          onChange={(event) => setQuestion(event.target.value)}
        />
        <Button type="submit" aria-label="Ask" disabled={isRunning || !question.trim()}>
          <LineIcon name="send" className="size-4" />
        </Button>
      </form>
    </>
  );
};
