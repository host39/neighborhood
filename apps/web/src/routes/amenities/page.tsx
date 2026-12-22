import { fetchAmenities, fetchReservations } from "@web/api/routes/amenities";
import { AmenityDetails } from "@web/components/Amenities/AmenityDetails";
import { AmenityDialog } from "@web/components/Amenities/AmenityDialog";
import { ReservationRow } from "@web/components/Amenities/ReservationRow";
import Button from "@web/components/Button/Button";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { PageHeader } from "@web/components/Layout/PageHeader";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { SplitPage } from "@web/components/Layout/SplitPage";
import { ListView } from "@web/components/Lists/ListView";
import { Loading } from "@web/components/Lists/Loading";
import { Pill } from "@web/components/Lists/Pill";
import { Row } from "@web/components/Lists/Row";
import { useList } from "@web/hooks/useList";
import { useLive } from "@web/live/events";
import NotFoundPage from "@web/routes/not-found/page";
import path from "@web/routes/path";
import { useSession } from "@web/session/context";
import { type FC, useState } from "react";
import { generatePath, useParams } from "react-router-dom";

const ALL = Number.MAX_SAFE_INTEGER;

const AmenitiesPage: FC = () => {
  const { id } = useParams();
  const { isAdministrator } = useSession();
  const [isAdding, setIsAdding] = useState(false);
  const live = useLive("reservations");
  const amenities = useList(
    "amenities",
    (_, signal) => fetchAmenities(isAdministrator, ALL, signal),
    live
  );
  const reservations = useList(
    "reservations",
    (wanted, signal) => fetchReservations(true, wanted, signal),
    live
  );
  const selected = amenities.data?.items.find((amenity) => amenity.id === id);
  const missing = amenities.data ? <NotFoundPage /> : <Loading />;
  return (
    <SplitPage
      back={path.amenities}
      panel={id && (selected ? <AmenityDetails key={id} amenity={selected} /> : missing)}
    >
      {!id && <PageTitle page="Amenities" />}
      <PageHeader
        title="Amenities"
        actions={
          isAdministrator && (
            <Button onClick={() => setIsAdding(true)}>
              <LineIcon name="plus" className="size-4" />
              Add Amenity
            </Button>
          )
        }
      />
      <ListView list={amenities} empty="No Amenities Yet">
        {(amenity) => (
          <Row
            key={amenity.id}
            to={generatePath(path.amenity, { id: amenity.id })}
            isSelected={amenity.id === id}
            title={amenity.name}
            end={amenity.archivedAt && <Pill tone="plain">Archived</Pill>}
          />
        )}
      </ListView>
      <h2 className="section-heading mt-8 border-b border-line pb-2">
        {isAdministrator ? "Coming Bookings" : "My Bookings"}
      </h2>
      <ListView list={reservations} empty="Nothing Booked">
        {(reservation) => <ReservationRow key={reservation.id} reservation={reservation} />}
      </ListView>
      {isAdding && <AmenityDialog onClose={() => setIsAdding(false)} />}
    </SplitPage>
  );
};

export default AmenitiesPage;
