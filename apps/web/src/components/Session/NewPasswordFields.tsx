import { Field } from "@web/components/Form/Field";
import type { FC } from "react";

export type NewPassword = { password: string; repeated: string };

type NewPasswordFieldsProps = {
  value: NewPassword;
  onChange: (value: NewPassword) => void;
  label?: string;
};

export const NewPasswordFields: FC<NewPasswordFieldsProps> = ({
  value,
  onChange,
  label = "Password",
}) => (
  <>
    <Field
      label={label}
      hint="At least 12 characters."
      type="password"
      autoComplete="new-password"
      required
      value={value.password}
      onChange={(event) => onChange({ ...value, password: event.target.value })}
    />
    <Field
      label="Repeat Password"
      type="password"
      autoComplete="new-password"
      required
      value={value.repeated}
      onChange={(event) => onChange({ ...value, repeated: event.target.value })}
    />
  </>
);
