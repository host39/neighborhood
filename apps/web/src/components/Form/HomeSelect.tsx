import { Select } from "@web/components/Form/Select";
import { useSession } from "@web/session/context";
import type { FC } from "react";

/** Which of their homes a person means. Most have one, and then there is no question. */
export const HomeSelect: FC<{ value: string; onChange: (id: string) => void }> = ({
  value,
  onChange,
}) => {
  const { homes } = useSession();
  return homes.length > 1 ? (
    <Select
      label="Home"
      options={homes.map(({ id, label }) => ({ value: id, label }))}
      value={value}
      onChange={(event) => onChange(event.target.value)}
    />
  ) : null;
};
