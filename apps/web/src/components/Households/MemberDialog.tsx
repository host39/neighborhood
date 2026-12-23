import type { MemberResponse } from "@neighborhood/contracts";
import { saveMember } from "@web/api/routes/households";
import { Select } from "@web/components/Form/Select";
import {
  MEMBERSHIPS,
  type Membership,
  membershipOf,
  toMember,
} from "@web/components/Households/membership";
import { FormDialog } from "@web/components/Modal/FormDialog";
import { type FC, useState } from "react";

type MemberDialogProps = {
  householdId: string;
  member: MemberResponse;
  name: string;
  onSaved: () => void;
  onClose: () => void;
};

export const MemberDialog: FC<MemberDialogProps> = ({
  householdId,
  member,
  name,
  onSaved,
  onClose,
}) => {
  const [membership, setMembership] = useState<Membership>(membershipOf(member));
  return (
    <FormDialog
      title={name}
      action="Save"
      onSubmit={async () => {
        await saveMember(householdId, member.userId, toMember(membership));
        onSaved();
      }}
      onClose={onClose}
    >
      <Select
        label="Belongs Here As"
        options={MEMBERSHIPS}
        value={membership}
        onChange={(event) => setMembership(event.target.value as Membership)}
      />
      <p className="text-xs text-muted">
        The gate and the household see who answered for a visitor as what.
      </p>
    </FormDialog>
  );
};
