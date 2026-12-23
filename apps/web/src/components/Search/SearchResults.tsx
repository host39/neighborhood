import { search } from "@web/api/routes/search";
import { EmptyState } from "@web/components/Lists/EmptyState";
import { Pill } from "@web/components/Lists/Pill";
import { RemoteView } from "@web/components/Lists/RemoteView";
import { Row } from "@web/components/Lists/Row";
import { resultGroups } from "@web/components/Search/results";
import { useDebounced } from "@web/hooks/useDebounced";
import { useRemote } from "@web/hooks/useRemote";
import type { FC } from "react";

const TYPING_MS = 200;

type SearchResultsProps = {
  query: string;
  onOpen: () => void;
};

export const SearchResults: FC<SearchResultsProps> = ({ query, onOpen }) => {
  const wanted = useDebounced(query.trim(), TYPING_MS);
  const isReady = wanted.length > 1;
  const remote = useRemote(isReady ? wanted : undefined, (signal) => search(wanted, signal));
  if (!isReady) {
    return (
      <p className="py-3 text-[13px] text-muted">
        Type two letters or more. Messages are encrypted, so they are not searched.
      </p>
    );
  }
  return (
    <RemoteView remote={remote}>
      {(found) => {
        const groups = resultGroups(found);
        return groups.length === 0 ? (
          <EmptyState title="Nothing Found" />
        ) : (
          groups.map(({ title, results }) => (
            <section key={title} className="mb-3">
              <h3 className="section-heading border-b border-line pb-1.5">{title}</h3>
              <ul className="divide-y divide-line">
                {results.map(({ id, pill, ...result }) => (
                  <Row
                    key={id}
                    {...result}
                    onOpen={onOpen}
                    end={pill && <Pill tone={pill.tone}>{pill.label}</Pill>}
                  />
                ))}
              </ul>
            </section>
          ))
        );
      }}
    </RemoteView>
  );
};
