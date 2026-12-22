import { fetchPhoto } from "@web/api/routes/gate";
import { useRemote } from "@web/hooks/useRemote";
import { type FC, useEffect, useState } from "react";

/** The photo of a visitor, which needs the session and so has no address of its own. */
export const VisitorPhoto: FC<{ id: string; className: string }> = ({ id, className }) => {
  const { data } = useRemote(id, () => fetchPhoto(id));
  const [url, setUrl] = useState<string>();

  useEffect(() => {
    if (!data) {
      return;
    }
    const next = URL.createObjectURL(data);
    setUrl(next);
    return () => URL.revokeObjectURL(next);
  }, [data]);

  return url ? (
    <img src={url} alt="The visitor" className={`rounded-lg object-cover ${className}`} />
  ) : (
    <div className={`rounded-lg bg-hover ${className}`} />
  );
};
