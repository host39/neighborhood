import type { VisitResponse } from "@neighborhood/contracts";
import { Pill } from "@web/components/Lists/Pill";
import { Row } from "@web/components/Lists/Row";
import { formatMoment, KIND_LABELS } from "@web/format";
import type { FC } from "react";

export const VisitRow: FC<{ visit: VisitResponse }> = ({ visit }) => (
  <Row
    title={visit.visitorName}
    detail={`${KIND_LABELS[visit.kind]} for ${visit.householdLabel}, ${formatMoment(visit.enteredAt)}`}
    end={<Pill tone="plain">{visit.passId ? "With a Pass" : "Approved"}</Pill>}
  />
);
