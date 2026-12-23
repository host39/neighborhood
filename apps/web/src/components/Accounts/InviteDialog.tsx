import type { HouseholdResponse, Role } from "@neighborhood/contracts";
import type { EnrollmentResponse } from "@rsauth/contracts";
import { invitePerson } from "@web/api/routes/accounts";
import { saveMember } from "@web/api/routes/households";
import { assignDuty } from "@web/api/routes/team";
import { accountRole, dutyOf, ROLES } from "@web/components/Accounts/roles";
import { Field } from "@web/components/Form/Field";
import { Select } from "@web/components/Form/Select";
import { MEMBERSHIPS, type Membership, toMember } from "@web/components/Households/membership";
import { FormDialog } from "@web/components/Modal/FormDialog";
import { type FC, useState } from "react";

type InviteDialogProps = {
  households: HouseholdResponse[];
  onInvited: (enrollment: EnrollmentResponse) => void;
  onClose: () => void;
};

export const InviteDialog: FC<InviteDialogProps> = ({ households, onInvited, onClose }) => {
  const [displayName, setDisplayName] = useState("");
  const [username, setUsername] = useState("");
  const [role, setRole] = useState<Role>("resident");
  const [householdId, setHouseholdId] = useState("");
  const [membership, setMembership] = useState<Membership>("owner");

  const submit = async () => {
    const enrollment = await invitePerson({
      username: username.trim(),
      displayName: displayName.trim(),
      role: accountRole(role),
    });
    // The account is there now, so its link is shown even if the duty or the household fails.
    onInvited(enrollment);
    const duty = dutyOf(role);
    if (duty) {
      await assignDuty(enrollment.user.id, duty);
    }
    if (householdId && role !== "gate") {
      await saveMember(householdId, enrollment.user.id, toMember(membership));
    }
  };

  return (
    <FormDialog title="Invite" action="Invite" onSubmit={submit} onClose={onClose}>
      <Field
        label="Name"
        required
        maxLength={80}
        data-focus
        value={displayName}
        onChange={(event) => setDisplayName(event.target.value)}
      />
      <Field
        label="Username"
        hint="3 to 32 letters, digits or underscores."
        required
        pattern="[A-Za-z0-9_]{3,32}"
        autoCapitalize="none"
        autoComplete="off"
        value={username}
        onChange={(event) => setUsername(event.target.value)}
      />
      <Select
        label="Role"
        options={ROLES}
        value={role}
        onChange={(event) => setRole(event.target.value as Role)}
      />
      {role !== "gate" && (
        <Select
          label="Home"
          options={[
            { value: "", label: "None Yet" },
            ...households.map(({ id, label }) => ({ value: id, label })),
          ]}
          value={householdId}
          onChange={(event) => setHouseholdId(event.target.value)}
        />
      )}
      {role !== "gate" && householdId && (
        <Select
          label="Belongs There As"
          options={MEMBERSHIPS}
          value={membership}
          onChange={(event) => setMembership(event.target.value as Membership)}
        />
      )}
    </FormDialog>
  );
};
