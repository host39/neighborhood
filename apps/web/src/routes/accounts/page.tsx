import type { EnrollmentResponse } from "@rsauth/contracts";
import { fetchPeople } from "@web/api/routes/accounts";
import { fetchHouseholds } from "@web/api/routes/households";
import { AccountRow } from "@web/components/Accounts/AccountRow";
import { InviteDialog } from "@web/components/Accounts/InviteDialog";
import { LinkDialog } from "@web/components/Accounts/LinkDialog";
import Button from "@web/components/Button/Button";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { Page } from "@web/components/Layout/Page";
import { PageHeader } from "@web/components/Layout/PageHeader";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { RemoteView } from "@web/components/Lists/RemoteView";
import { useRemote } from "@web/hooks/useRemote";
import { useSession } from "@web/session/context";
import { type FC, useState } from "react";

const ALL = Number.MAX_SAFE_INTEGER;

const AccountsPage: FC = () => {
  const { user } = useSession();
  const [isInviting, setIsInviting] = useState(false);
  const [enrollment, setEnrollment] = useState<EnrollmentResponse>();
  const people = useRemote("people", fetchPeople);
  const households = useRemote("households", (signal) => fetchHouseholds(false, ALL, signal));
  return (
    <Page>
      <PageTitle page="Accounts" />
      <PageHeader
        title="Accounts"
        actions={
          <Button disabled={!households.data} onClick={() => setIsInviting(true)}>
            <LineIcon name="plus" className="size-4" />
            Invite
          </Button>
        }
      />
      <RemoteView remote={people}>
        {(found) => (
          <ul className="divide-y divide-line">
            {found
              .toSorted((left, right) => Number(right.pending) - Number(left.pending))
              .map((person) => (
                <AccountRow
                  key={person.id}
                  person={person}
                  isSelf={person.id === user.id}
                  onChanged={people.reload}
                  onLink={setEnrollment}
                />
              ))}
          </ul>
        )}
      </RemoteView>
      {isInviting && (
        <InviteDialog
          households={households.data?.items ?? []}
          onInvited={(next) => {
            setEnrollment(next);
            people.reload();
          }}
          onClose={() => setIsInviting(false)}
        />
      )}
      {enrollment && !isInviting && (
        <LinkDialog enrollment={enrollment} onClose={() => setEnrollment(undefined)} />
      )}
    </Page>
  );
};

export default AccountsPage;
