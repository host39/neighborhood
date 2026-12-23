import { Modal } from "@web/components/Modal/Modal";
import { Keys } from "@web/components/Shortcuts/Keys";
import type { ShortcutGroup } from "@web/components/Shortcuts/shortcuts";
import type { FC } from "react";

type ShortcutsDialogProps = {
  groups: ShortcutGroup[];
  onClose: () => void;
};

export const ShortcutsDialog: FC<ShortcutsDialogProps> = ({ groups, onClose }) => (
  <Modal title="Keyboard Shortcuts" onClose={onClose}>
    <div className="grid gap-x-6 gap-y-5 sm:grid-cols-2">
      {groups.map(({ title, shortcuts }) => (
        <section key={title}>
          <h3 className="section-heading border-b border-line pb-2">{title}</h3>
          <ul className="divide-y divide-line">
            {shortcuts.map(({ label, keys }) => (
              <li key={label} className="flex items-center justify-between gap-3 py-2">
                {label}
                <Keys keys={keys} />
              </li>
            ))}
          </ul>
        </section>
      ))}
    </div>
  </Modal>
);
