import type { Page } from "@web/api/client";
import Button from "@web/components/Button/Button";
import { EmptyState } from "@web/components/Lists/EmptyState";
import { RemoteView } from "@web/components/Lists/RemoteView";
import type { List } from "@web/hooks/useList";
import type { ReactNode } from "react";

type ListViewProps<T> = {
  list: List<Page<T>>;
  empty: string;
  /** What to do about an empty list. */
  emptyAction?: ReactNode;
  children: (item: T) => ReactNode;
  className?: string;
};

export function ListView<T extends object>({
  list,
  empty,
  emptyAction,
  children,
  className = "divide-y divide-line",
}: ListViewProps<T>) {
  return (
    <RemoteView remote={list}>
      {({ items }) =>
        items.length === 0 ? (
          <EmptyState title={empty}>{emptyAction}</EmptyState>
        ) : (
          <>
            <ul className={className}>{items.map(children)}</ul>
            {list.showMore && (
              <div className="flex justify-center py-4">
                <Button variant="secondary" disabled={list.isLoading} onClick={list.showMore}>
                  Show More
                </Button>
              </div>
            )}
          </>
        )
      }
    </RemoteView>
  );
}
