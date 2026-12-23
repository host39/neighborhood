import type { SearchResponse } from "@neighborhood/contracts";
import type { Tone } from "@web/components/Lists/Pill";
import { CATEGORIES, STATUSES } from "@web/components/Tickets/status";
import { formatArea, formatDay, formatMoment, KIND_LABELS, requestLabel } from "@web/format";
import path from "@web/routes/path";
import { generatePath } from "react-router-dom";

export type Result = {
  id: string;
  to: string;
  title: string;
  detail: string;
  pill?: { label: string; tone: Tone };
};

export type ResultGroup = { title: string; results: Result[] };

const overduePill = (overdue: number): Result["pill"] =>
  overdue > 0
    ? { label: `${overdue} ${overdue === 1 ? "Bill" : "Bills"} Overdue`, tone: "bad" }
    : undefined;

/** What was found, by kind, without the kinds that have nothing. */
export function resultGroups(found: SearchResponse): ResultGroup[] {
  const groups: ResultGroup[] = [
    {
      title: "Homes",
      results: found.homes.map(({ id, label, area, residents, overdue }) => ({
        id,
        to: generatePath(path.household, { id }),
        title: label,
        detail: [...residents, formatArea(area)].join(", "),
        pill: overduePill(overdue),
      })),
    },
    {
      title: "Neighbors",
      results: found.neighbors.map(({ userId, name, households }) => ({
        id: userId,
        to: generatePath(path.neighbor, { id: userId }),
        title: name,
        detail: households.join(", "),
      })),
    },
    {
      title: "Tickets",
      results: found.tickets.map(({ id, title, householdLabel, category, status, updatedAt }) => ({
        id,
        to: generatePath(path.ticket, { id }),
        title,
        detail: `${householdLabel}, ${CATEGORIES[category]}, ${formatMoment(updatedAt)}`,
        pill: STATUSES[status],
      })),
    },
    {
      title: "Gate",
      results: found.visitors.map((request) => ({
        id: request.id,
        to: generatePath(path.visitor, { id: request.id }),
        title: request.visitorName,
        detail: `${KIND_LABELS[request.kind]} for ${request.householdLabel}, ${formatMoment(request.createdAt)}, ${requestLabel(request)}`,
      })),
    },
    {
      title: "Posts",
      results: found.posts.map(({ id, title, authorName, createdAt }) => ({
        id,
        to: path.posts,
        title,
        detail: `${authorName ?? "Former Neighbor"}, ${formatDay(createdAt)}`,
      })),
    },
    {
      title: "Amenities",
      results: found.amenities.map(({ id, name, description }) => ({
        id,
        to: generatePath(path.amenity, { id }),
        title: name,
        detail: description ?? "",
      })),
    },
  ];
  return groups.filter(({ results }) => results.length > 0);
}
