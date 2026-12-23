import type { HouseholdChoiceResponse, VisitorKind } from "@neighborhood/contracts";
import { refusal } from "@web/api/client";
import { askResident, sendPhoto } from "@web/api/routes/gate";
import { fetchChoices } from "@web/api/routes/households";
import Button from "@web/components/Button/Button";
import { Choices } from "@web/components/Form/Choices";
import { Field } from "@web/components/Form/Field";
import { shrinkPhoto } from "@web/components/Gate/photo";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { Notice } from "@web/components/Notice/Notice";
import { KIND_LABELS } from "@web/format";
import { useAction } from "@web/hooks/useAction";
import { useRemote } from "@web/hooks/useRemote";
import { touch } from "@web/live/events";
import { log } from "@web/logging";
import { type FC, useEffect, useId, useRef, useState } from "react";

const KINDS = (Object.keys(KIND_LABELS) as VisitorKind[]).map((value) => ({
  value,
  label: KIND_LABELS[value],
}));

const EMPTY = { home: "", visitorName: "", phone: "", note: "" };

function findHome(homes: HouseholdChoiceResponse[], typed: string): string {
  const wanted = typed.trim().toLowerCase();
  const home = homes.find(({ label }) => label.toLowerCase() === wanted);
  if (!home) {
    throw refusal("Choose a home from the list.", "VALIDATION_ERROR");
  }
  return home.id;
}

/** A visitor without a pass. The household gets the question on its phones. */
export const VisitorForm: FC<{ gateId?: string }> = ({ gateId }) => {
  const { data: homes, error: homesError } = useRemote("homes", fetchChoices);
  const [kind, setKind] = useState<VisitorKind>("delivery");
  const [typed, setTyped] = useState(EMPTY);
  const [photo, setPhoto] = useState<Blob>();
  const [preview, setPreview] = useState<string>();
  const [photoProblem, setPhotoProblem] = useState<string>();
  const camera = useRef<HTMLInputElement>(null);
  const listId = useId();
  const { isRunning, error, run } = useAction();

  useEffect(() => {
    if (!photo) {
      setPreview(undefined);
      return;
    }
    const url = URL.createObjectURL(photo);
    setPreview(url);
    return () => URL.revokeObjectURL(url);
  }, [photo]);

  const takePhoto = async (file?: File) => {
    if (!file) {
      return;
    }
    try {
      setPhotoProblem(undefined);
      setPhoto(await shrinkPhoto(file));
    } catch (reason) {
      log("warn", "web.photo.failed", { reason: String(reason) });
      setPhotoProblem("This photo cannot be read. Take another one.");
    }
  };

  const submit = async () => {
    const { visitorName, phone, note, home } = typed;
    const request = await askResident({
      householdId: findHome(homes ?? [], home),
      gateId,
      kind,
      visitorName: visitorName.trim(),
      phone: phone.trim() || undefined,
      note: note.trim() || undefined,
    });
    if (photo) {
      try {
        await sendPhoto(request.id, photo);
      } catch (reason) {
        log("warn", "web.photo.send.failed", { reason: String(reason) });
        setPhotoProblem("The resident was asked, but the photo could not be sent.");
      }
    }
    setTyped(EMPTY);
    setPhoto(undefined);
    touch("visitors");
  };

  const shown = photoProblem ?? error;
  return (
    <form
      className="card flex flex-col gap-4"
      onSubmit={(event) => {
        event.preventDefault();
        run(submit);
      }}
    >
      <h2 className="section-heading">New Visitor</h2>
      <div className="flex items-center gap-3">
        {preview ? (
          <img src={preview} alt="The visitor" className="size-24 rounded-lg object-cover" />
        ) : (
          <div className="flex size-24 items-center justify-center rounded-lg bg-hover text-muted">
            <LineIcon name="camera" className="size-7" />
          </div>
        )}
        <Button variant="secondary" onClick={() => camera.current?.click()}>
          {photo ? "Retake Photo" : "Take Photo"}
        </Button>
        <input
          ref={camera}
          type="file"
          accept="image/*"
          capture="environment"
          aria-label="Photo of the Visitor"
          className="hidden"
          onChange={(event) => {
            takePhoto(event.target.files?.[0]);
            event.target.value = "";
          }}
        />
      </div>
      <Choices label="Kind of Visitor" value={kind} options={KINDS} onChange={setKind} />
      <div className="grid gap-4 sm:grid-cols-2">
        <Field
          label="Name"
          required
          maxLength={80}
          autoComplete="off"
          value={typed.visitorName}
          onChange={(event) => setTyped({ ...typed, visitorName: event.target.value })}
        />
        <Field
          label="Home"
          required
          list={listId}
          autoComplete="off"
          value={typed.home}
          onChange={(event) => setTyped({ ...typed, home: event.target.value })}
        />
        <datalist id={listId}>
          {homes?.map(({ id, label }) => (
            <option key={id} value={label} />
          ))}
        </datalist>
        <Field
          label="Phone"
          type="tel"
          maxLength={24}
          autoComplete="off"
          value={typed.phone}
          onChange={(event) => setTyped({ ...typed, phone: event.target.value })}
        />
        <Field
          label="Note"
          maxLength={500}
          autoComplete="off"
          value={typed.note}
          onChange={(event) => setTyped({ ...typed, note: event.target.value })}
        />
      </div>
      {shown && <Notice tone="error">{shown}</Notice>}
      {homesError !== undefined && (
        <Notice tone="error">The homes could not be loaded. Open this page again.</Notice>
      )}
      <Button type="submit" disabled={isRunning || !homes}>
        {isRunning ? "Asking" : "Ask the Resident"}
      </Button>
    </form>
  );
};
