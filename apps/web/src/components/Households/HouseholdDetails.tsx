import type { MemberResponse } from "@neighborhood/contracts";
import { fetchPeople } from "@web/api/routes/accounts";
import {
  fetchHousehold,
  removeMember,
  saveMember,
  updateHousehold,
} from "@web/api/routes/households";
import Button from "@web/components/Button/Button";
import { Select } from "@web/components/Form/Select";
import { HouseholdDialog } from "@web/components/Households/HouseholdDialog";
import { MemberDialog } from "@web/components/Households/MemberDialog";
import {
  MEMBERSHIPS,
  type Membership,
  membershipLabel,
  toMember,
} from "@web/components/Households/membership";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { Avatar } from "@web/components/Lists/Avatar";
import { EmptyState } from "@web/components/Lists/EmptyState";
import { Pill } from "@web/components/Lists/Pill";
import { RemoteView } from "@web/components/Lists/RemoteView";
import { Row } from "@web/components/Lists/Row";
import { FormDialog } from "@web/components/Modal/FormDialog";
import { Notice } from "@web/components/Notice/Notice";
import { formatArea, formatDay } from "@web/format";
import { useAction } from "@web/hooks/useAction";
import { useRemote } from "@web/hooks/useRemote";
import { type FC, useState } from "react";

const UNKNOWN = "Disabled Account";

type AddMemberProps = { id: string; members: MemberResponse[]; onAdded: () => void };

const AddMember: FC<AddMemberProps> = ({ id, members, onAdded }) => {
  const { data: people } = useRemote("people", fetchPeople);
  const [userId, setUserId] = useState("");
  const [membership, setMembership] = useState<Membership>("owner");
  const { isRunning, error, run } = useAction();
  const candidates = (people ?? []).filter(
    (person) =>
      !person.disabled &&
      !person.pending &&
      person.role !== "manager" &&
      !members.some((member) => member.userId === person.id)
  );
  return (
    <form
      className="flex flex-col gap-3"
      onSubmit={async (event) => {
        event.preventDefault();
        if (await run(() => saveMember(id, userId, toMember(membership)))) {
          setUserId("");
          onAdded();
        }
      }}
    >
      <Select
        label="Add Somebody"
        required
        options={[
          { value: "", label: "Choose an Account" },
          ...candidates.map((person) => ({
            value: person.id,
            label: `${person.displayName} (${person.username})`,
          })),
        ]}
        value={userId}
        onChange={(event) => setUserId(event.target.value)}
      />
      <Select
        label="Belongs Here As"
        options={MEMBERSHIPS}
        value={membership}
        onChange={(event) => setMembership(event.target.value as Membership)}
      />
      {error && <Notice tone="error">{error}</Notice>}
      <Button
        type="submit"
        variant="secondary"
        className="self-start"
        disabled={isRunning || !userId}
      >
        Add
      </Button>
    </form>
  );
};

type HouseholdDetailsProps = { id: string; onChanged: () => void };

export const HouseholdDetails: FC<HouseholdDetailsProps> = ({ id, onChanged }) => {
  const remote = useRemote(id, () => fetchHousehold(id));
  const [isEditing, setIsEditing] = useState(false);
  const [changing, setChanging] = useState<MemberResponse>();
  const [leaving, setLeaving] = useState<MemberResponse>();
  const { isRunning, error, run } = useAction();
  const refresh = () => {
    remote.reload();
    onChanged();
  };
  return (
    <RemoteView remote={remote}>
      {({ household, members }) => (
        <div className="flex flex-col gap-4">
          <PageTitle page="Household" />
          <div>
            <h2 className="text-xl font-semibold break-words">{household.label}</h2>
            <p className="flex items-center gap-2 text-muted">
              {formatArea(household.area)}
              {household.archivedAt && <Pill tone="plain">Archived</Pill>}
            </p>
          </div>
          <div className="flex flex-wrap gap-2">
            <Button variant="secondary" onClick={() => setIsEditing(true)}>
              Edit
            </Button>
            <Button
              variant="secondary"
              disabled={isRunning}
              onClick={async () => {
                await run(() => updateHousehold(id, { archived: !household.archivedAt }));
                refresh();
              }}
            >
              {household.archivedAt ? "Restore" : "Archive"}
            </Button>
          </div>
          {error && <Notice tone="error">{error}</Notice>}
          <h3 className="section-heading border-b border-line pb-2">People</h3>
          {members.length === 0 ? (
            <EmptyState title="Nobody Yet" />
          ) : (
            <ul className="-mt-4 divide-y divide-line">
              {members.map((member) => (
                <Row
                  key={member.userId}
                  start={<Avatar name={member.name ?? UNKNOWN} />}
                  title={member.name ?? UNKNOWN}
                  detail={`${membershipLabel(member)}, Since ${formatDay(member.since)}`}
                  end={
                    <>
                      <Button variant="secondary" onClick={() => setChanging(member)}>
                        Change
                        <span className="sr-only"> {member.name ?? UNKNOWN}</span>
                      </Button>
                      <Button variant="secondary" onClick={() => setLeaving(member)}>
                        Remove
                        <span className="sr-only"> {member.name ?? UNKNOWN}</span>
                      </Button>
                    </>
                  }
                />
              ))}
            </ul>
          )}
          {!household.archivedAt && <AddMember id={id} members={members} onAdded={refresh} />}
          {isEditing && (
            <HouseholdDialog
              household={household}
              onSaved={refresh}
              onClose={() => setIsEditing(false)}
            />
          )}
          {changing && (
            <MemberDialog
              householdId={id}
              member={changing}
              name={changing.name ?? UNKNOWN}
              onSaved={refresh}
              onClose={() => setChanging(undefined)}
            />
          )}
          {leaving && (
            <FormDialog
              title={`Remove ${leaving.name ?? UNKNOWN}?`}
              action="Remove"
              isDanger
              onSubmit={async () => {
                await removeMember(id, leaving.userId);
                refresh();
              }}
              onClose={() => setLeaving(undefined)}
            >
              <p>
                They no longer see anything of {household.label}, and their gate passes stop
                working.
              </p>
            </FormDialog>
          )}
        </div>
      )}
    </RemoteView>
  );
};
