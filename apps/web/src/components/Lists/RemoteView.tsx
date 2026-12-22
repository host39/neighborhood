import { describeError } from "@web/api/client";
import Button from "@web/components/Button/Button";
import { Loading } from "@web/components/Lists/Loading";
import { Notice } from "@web/components/Notice/Notice";
import type { Remote } from "@web/hooks/useRemote";
import type { ReactNode } from "react";

type RemoteViewProps<T> = {
  remote: Remote<T>;
  children: (data: T) => ReactNode;
};

/** What was loaded, or that it is loading, or why it cannot be loaded. */
export function RemoteView<T>({ remote: { data, error, reload }, children }: RemoteViewProps<T>) {
  return (
    <>
      {error !== undefined && (
        <Notice
          tone="error"
          actions={
            <Button variant="secondary" onClick={reload}>
              Try Again
            </Button>
          }
        >
          {describeError(error)}
        </Notice>
      )}
      {data !== undefined && children(data)}
      {data === undefined && error === undefined && <Loading />}
    </>
  );
}
