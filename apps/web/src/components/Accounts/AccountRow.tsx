import type { Role } from "@neighborhood/contracts";
import type { EnrollmentResponse, UserResponse } from "@rsauth/contracts";
import {
  approvePerson,
  rejectPerson,
  renewEnrollment,
  updatePerson,
} from "@web/api/routes/accounts";
import { accountRole, changeRole, ROLES, roleLabel } from "@web/components/Accounts/roles";
import Button from "@web/components/Button/Button";
import { Select } from "@web/components/Form/Select";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { Avatar } from "@web/components/Lists/Avatar";
import { Pill } from "@web/components/Lists/Pill";
import { Row } from "@web/components/Lists/Row";
import { Menu } from "@web/components/Menu/Menu";
import { MenuItem } from "@web/components/Menu/MenuItem";
import { FormDialog } from "@web/components/Modal/FormDialog";
import { useAction } from "@web/hooks/useAction";
import { type FC, useState } from "react";

type AccountRowProps = {
  person: UserResponse;
  role: Role;
  /** People cannot take their own role or access away. */
  isSelf: boolean;
  onChanged: () => void;
  onLink: (enrollment: EnrollmentResponse) => void;
};

type Dialog = "role" | "disable" | "reject" | "password";

export const AccountRow: FC<AccountRowProps> = ({
  person,
  role: current,
  isSelf,
  onChanged,
  onLink,
}) => {
  const [dialog, setDialog] = useState<Dialog>();
  const [role, setRole] = useState(current);
  const { isRunning, error, run } = useAction();
  const { id, displayName, username, disabled, pending } = person;
  const close = () => setDialog(undefined);
  const changing = (task: () => Promise<unknown>) => async () => {
    await task();
    onChanged();
  };

  return (
    <>
      <Row
        start={<Avatar name={displayName} />}
        title={displayName}
        detail={error ?? `${username}, ${roleLabel(current)}`}
        end={
          <>
            {pending && (
              <>
                <Pill tone="waiting">Waiting</Pill>
                <Button variant="secondary" onClick={() => setDialog("reject")}>
                  Reject
                </Button>
                <Button disabled={isRunning} onClick={() => run(changing(() => approvePerson(id)))}>
                  Approve
                </Button>
              </>
            )}
            {disabled && <Pill tone="bad">Disabled</Pill>}
            {!pending && !isSelf && (
              <Menu
                label={`Actions for ${displayName}`}
                trigger={<LineIcon name="more" className="size-4" />}
                triggerClassName="flex size-11 items-center justify-center rounded-md hover:bg-hover sm:size-8"
              >
                <MenuItem icon="people" onSelect={() => setDialog("role")}>
                  Change Role
                </MenuItem>
                <MenuItem icon="lock" onSelect={() => setDialog("password")}>
                  Link for a New Password
                </MenuItem>
                {disabled ? (
                  <MenuItem
                    icon="check"
                    onSelect={() => run(changing(() => updatePerson(id, { disabled: false })))}
                  >
                    Enable
                  </MenuItem>
                ) : (
                  <MenuItem icon="close" isDanger onSelect={() => setDialog("disable")}>
                    Disable
                  </MenuItem>
                )}
              </Menu>
            )}
          </>
        }
      />
      {dialog === "role" && (
        <FormDialog
          title={`Role of ${displayName}`}
          action="Save"
          isReady={role !== current}
          onSubmit={changing(() => changeRole(id, current, role))}
          onClose={close}
        >
          <Select
            label="Role"
            options={ROLES}
            value={role}
            onChange={(event) => setRole(event.target.value as Role)}
          />
          {accountRole(role) !== accountRole(current) && (
            <p className="text-muted">This signs them out everywhere.</p>
          )}
        </FormDialog>
      )}
      {dialog === "password" && (
        <FormDialog
          title="New Password"
          action="Make Link"
          onSubmit={async () => onLink(await renewEnrollment(id))}
          onClose={close}
        >
          <p>
            {displayName} sets a new password with the link. To read their messages, they also need
            their recovery key once. You cannot open their messages.
          </p>
        </FormDialog>
      )}
      {dialog === "disable" && (
        <FormDialog
          title={`Disable ${displayName}?`}
          action="Disable"
          isDanger
          onSubmit={changing(() => updatePerson(id, { disabled: true }))}
          onClose={close}
        >
          <p>They are signed out and cannot sign in. Their gate passes stop working.</p>
        </FormDialog>
      )}
      {dialog === "reject" && (
        <FormDialog
          title={`Reject ${displayName}?`}
          action="Reject"
          isDanger
          onSubmit={changing(() => rejectPerson(id))}
          onClose={close}
        >
          <p>This deletes the account.</p>
        </FormDialog>
      )}
    </>
  );
};
