import { fetchConversations, fetchNeighbors } from "@web/api/routes/community";
import { NeighborPanel } from "@web/components/Directory/NeighborPanel";
import { Field } from "@web/components/Form/Field";
import { PageHeader } from "@web/components/Layout/PageHeader";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { SplitPage } from "@web/components/Layout/SplitPage";
import { Avatar } from "@web/components/Lists/Avatar";
import { ListView } from "@web/components/Lists/ListView";
import { Loading } from "@web/components/Lists/Loading";
import { Pill } from "@web/components/Lists/Pill";
import { Row } from "@web/components/Lists/Row";
import { formatMoment } from "@web/format";
import { useDebounced } from "@web/hooks/useDebounced";
import { useList } from "@web/hooks/useList";
import { useRemote } from "@web/hooks/useRemote";
import { useLive } from "@web/live/events";
import path from "@web/routes/path";
import { useSession } from "@web/session/context";
import { type FC, useState } from "react";
import { generatePath, useParams } from "react-router-dom";

const ALL = Number.MAX_SAFE_INTEGER;
const SEARCH_WAIT_MS = 200;
const GONE = "Former Neighbor";

const DirectoryPage: FC = () => {
  const { id } = useParams();
  const { isResident } = useSession();
  const [typed, setTyped] = useState("");
  const search = useDebounced(typed.trim(), SEARCH_WAIT_MS);
  const neighbors = useList(`neighbors ${search}`, (wanted, signal) =>
    fetchNeighbors(search, wanted, signal)
  );
  const conversations = useList(
    isResident ? "conversations" : undefined,
    fetchConversations,
    useLive("messages")
  );
  // The opened neighbor can be further down than the list goes, or outside of the search.
  const everybody = useRemote(id, async (signal) => (await fetchNeighbors("", ALL, signal)).items);
  const neighbor = everybody.data?.find(({ userId }) => userId === id);
  const conversation = conversations.data?.items.find(({ userId }) => userId === id);

  return (
    <SplitPage
      back={path.directory}
      panel={
        id &&
        (everybody.data ? (
          <NeighborPanel
            key={id}
            userId={id}
            name={neighbor?.name ?? conversation?.name ?? GONE}
            neighbor={neighbor}
            onChanged={() => {
              everybody.reload();
              neighbors.reload();
            }}
          />
        ) : (
          <Loading />
        ))
      }
    >
      {!id && <PageTitle page="Directory" />}
      <PageHeader title="Directory" />
      <div className="mb-3 max-w-sm">
        <Field
          label="Search by Name or Home"
          type="search"
          value={typed}
          onChange={(event) => setTyped(event.target.value)}
        />
      </div>
      {!search && (conversations.data?.items.length ?? 0) > 0 && (
        <>
          <h2 className="section-heading border-b border-line pb-2">Messages</h2>
          <ListView list={conversations} empty="No Messages Yet">
            {({ userId, name, last, unread }) => (
              <Row
                key={userId}
                to={generatePath(path.neighbor, { id: userId })}
                isSelected={userId === id}
                start={<Avatar name={name ?? GONE} />}
                title={name ?? GONE}
                detail={formatMoment(last.createdAt)}
                end={unread > 0 && <Pill tone="good">{unread} Unread</Pill>}
              />
            )}
          </ListView>
          <h2 className="section-heading mt-8 border-b border-line pb-2">Neighbors</h2>
        </>
      )}
      <ListView list={neighbors} empty={search ? "Nobody Found" : "No Neighbors Yet"}>
        {({ userId, name, households, blocked, followed }) => (
          <Row
            key={userId}
            to={generatePath(path.neighbor, { id: userId })}
            isSelected={userId === id}
            start={<Avatar name={name} />}
            title={name}
            detail={households.join(", ")}
            end={
              blocked ? (
                <Pill tone="bad">Blocked</Pill>
              ) : (
                followed && <Pill tone="plain">Following</Pill>
              )
            }
          />
        )}
      </ListView>
    </SplitPage>
  );
};

export default DirectoryPage;
