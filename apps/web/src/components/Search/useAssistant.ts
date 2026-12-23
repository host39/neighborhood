import type { AssistantAnswerResponse, AssistantMessage } from "@neighborhood/contracts";
import { askAssistant } from "@web/api/routes/search";
import { useAction } from "@web/hooks/useAction";
import { useState } from "react";

export type Turn = { question: string; answer?: AssistantAnswerResponse };

export type Assistant = {
  turns: Turn[];
  isRunning: boolean;
  error?: string;
  /** Answers whether it worked. */
  ask: (question: string) => Promise<boolean>;
  startOver: () => void;
};

/** The server takes twenty messages, and earlier ones rarely matter. */
const REMEMBERED = 6;

function conversation(turns: Turn[], question: string): AssistantMessage[] {
  const earlier = turns.slice(-REMEMBERED).flatMap(({ question: text, answer }) =>
    answer
      ? [
          { speaker: "person" as const, text },
          { speaker: "assistant" as const, text: answer.text },
        ]
      : []
  );
  return [...earlier, { speaker: "person", text: question }];
}

/** One conversation, which only this tab keeps, until it is closed. */
export function useAssistant(): Assistant {
  const [turns, setTurns] = useState<Turn[]>([]);
  const { isRunning, error, run } = useAction();
  const ask = async (question: string) => {
    const earlier = turns;
    setTurns([...earlier, { question }]);
    let answer: AssistantAnswerResponse | undefined;
    const isAnswered = await run(async () => {
      answer = await askAssistant(conversation(earlier, question));
    });
    setTurns(isAnswered ? [...earlier, { question, answer }] : earlier);
    return isAnswered;
  };
  return { turns, isRunning, error, ask, startOver: () => setTurns([]) };
}
