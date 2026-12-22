import type { AmenityResponse } from "@neighborhood/contracts";
import { fetchSlots, updateAmenity } from "@web/api/routes/amenities";
import { AmenityDialog } from "@web/components/Amenities/AmenityDialog";
import { SlotRow } from "@web/components/Amenities/SlotRow";
import { SlotsDialog } from "@web/components/Amenities/SlotsDialog";
import Button from "@web/components/Button/Button";
import { HomeSelect } from "@web/components/Form/HomeSelect";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { EmptyState } from "@web/components/Lists/EmptyState";
import { RemoteView } from "@web/components/Lists/RemoteView";
import { Notice } from "@web/components/Notice/Notice";
import { useAction } from "@web/hooks/useAction";
import { useRemote } from "@web/hooks/useRemote";
import { touch, useLive } from "@web/live/events";
import { useSession } from "@web/session/context";
import { type FC, useState } from "react";

const DAYS_AHEAD = 21;

const weekday = new Intl.DateTimeFormat(undefined, { weekday: "short" });

function comingDays(): Date[] {
  const now = new Date();
  return Array.from(
    { length: DAYS_AHEAD },
    (_, index) => new Date(now.getFullYear(), now.getMonth(), now.getDate() + index)
  );
}

export const AmenityDetails: FC<{ amenity: AmenityResponse }> = ({ amenity }) => {
  const { homes, isAdministrator } = useSession();
  const [days] = useState(comingDays);
  const [chosen, setChosen] = useState<string>();
  const [householdId, setHouseholdId] = useState(homes[0]?.id);
  const [dialog, setDialog] = useState<"edit" | "slots">();
  const { isRunning, error, run } = useAction();
  const { id } = amenity;
  const slots = useRemote(
    id,
    (signal) => {
      const first = days[0] ?? new Date();
      const end = new Date(first.getFullYear(), first.getMonth(), first.getDate() + DAYS_AHEAD);
      return fetchSlots(id, first, end, signal);
    },
    useLive("reservations")
  );

  return (
    <div className="flex flex-col gap-4">
      <PageTitle page={amenity.name} />
      <div>
        <h2 className="text-xl font-semibold break-words">{amenity.name}</h2>
        {amenity.description && (
          <p className="mt-1 break-words whitespace-pre-wrap text-muted">{amenity.description}</p>
        )}
      </div>
      {isAdministrator && (
        <div className="flex flex-wrap gap-2">
          {!amenity.archivedAt && <Button onClick={() => setDialog("slots")}>Add Slots</Button>}
          <Button variant="secondary" onClick={() => setDialog("edit")}>
            Edit
          </Button>
          <Button
            variant="secondary"
            disabled={isRunning}
            onClick={async () => {
              await run(() => updateAmenity(id, { archived: !amenity.archivedAt }));
              touch("reservations");
            }}
          >
            {amenity.archivedAt ? "Restore" : "Archive"}
          </Button>
        </div>
      )}
      {error && <Notice tone="error">{error}</Notice>}
      {householdId && <HomeSelect value={householdId} onChange={setHouseholdId} />}
      <RemoteView remote={slots}>
        {(found) => {
          const isOn = (day: Date) => (slot: { startsAt: string }) =>
            new Date(slot.startsAt).toDateString() === day.toDateString();
          const open = days.filter((day) => found.some(isOn(day)));
          const day = open.find((candidate) => candidate.toDateString() === chosen) ?? open[0];
          if (!day) {
            return <EmptyState title="No Slots in the Next Three Weeks" />;
          }
          return (
            <>
              <fieldset aria-label="Day" className="-mx-1 flex min-w-0 gap-2 overflow-x-auto p-1">
                {open.map((candidate) => (
                  <button
                    key={candidate.toDateString()}
                    type="button"
                    aria-pressed={candidate === day}
                    className={`flex h-14 w-14 shrink-0 flex-col items-center justify-center rounded-lg border text-xs ${
                      candidate === day
                        ? "border-accent bg-accent-soft text-accent-ink"
                        : "border-line text-muted hover:bg-hover"
                    }`}
                    onClick={() => setChosen(candidate.toDateString())}
                  >
                    {weekday.format(candidate)}
                    <span className="text-base font-semibold">{candidate.getDate()}</span>
                  </button>
                ))}
              </fieldset>
              <ul className="divide-y divide-line">
                {found.filter(isOn(day)).map((slot) => (
                  <SlotRow key={slot.id} slot={slot} householdId={householdId} />
                ))}
              </ul>
            </>
          );
        }}
      </RemoteView>
      {dialog === "edit" && (
        <AmenityDialog amenity={amenity} onClose={() => setDialog(undefined)} />
      )}
      {dialog === "slots" && <SlotsDialog amenityId={id} onClose={() => setDialog(undefined)} />}
    </div>
  );
};
