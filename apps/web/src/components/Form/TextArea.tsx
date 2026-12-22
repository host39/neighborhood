import { type FC, type TextareaHTMLAttributes, useId } from "react";

type TextAreaProps = { label: string } & TextareaHTMLAttributes<HTMLTextAreaElement>;

export const TextArea: FC<TextAreaProps> = ({ label, ...area }) => {
  const id = useId();
  return (
    <div className="flex flex-col gap-1.5">
      <label htmlFor={id} className="field-label">
        {label}
      </label>
      <textarea id={id} rows={4} className="field-input h-auto py-2 sm:h-auto" {...area} />
    </div>
  );
};
