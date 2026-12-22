import { fetchReservations } from "@web/api/routes/amenities";
import { fetchPosts } from "@web/api/routes/community";
import { fetchRequests } from "@web/api/routes/gate";
import { fetchHouseholds } from "@web/api/routes/households";
import { fetchTickets } from "@web/api/routes/tickets";
import { ReservationRow } from "@web/components/Amenities/ReservationRow";
import { RequestRow } from "@web/components/Gate/RequestRow";
import { PostRow } from "@web/components/Home/PostRow";
import { Page } from "@web/components/Layout/Page";
import { PageHeader } from "@web/components/Layout/PageHeader";
import { Card } from "@web/components/Lists/Card";
import { ListView } from "@web/components/Lists/ListView";
import { TicketRow } from "@web/components/Tickets/TicketRow";
import { useGlance } from "@web/hooks/useGlance";
import { useRemote } from "@web/hooks/useRemote";
import path from "@web/routes/path";
import type { FC } from "react";
import { Link } from "react-router-dom";

const Tile: FC<{ label: string; value?: number; to: string }> = ({ label, value, to }) => (
  <Link to={to} className="card hover:border-muted">
    <span className="block text-[13px] text-muted">{label}</span>
    <span className="block text-2xl font-semibold">{value?.toLocaleString() ?? "…"}</span>
  </Link>
);

export const AdminHome: FC = () => {
  const waiting = useGlance("visitors", (wanted, signal) => fetchRequests(true, wanted, signal));
  const tickets = useGlance("tickets", (wanted, signal) => fetchTickets("open", wanted, signal));
  const reservations = useGlance("reservations", (wanted, signal) =>
    fetchReservations(true, wanted, signal)
  );
  const posts = useGlance("posts", fetchPosts);
  const households = useRemote("households", (signal) => fetchHouseholds(false, 1, signal));
  return (
    <Page>
      <PageHeader title="Home" />
      <div className="mb-4 grid grid-cols-2 gap-4 lg:grid-cols-4">
        <Tile label="Waiting at the Gate" value={waiting.data?.total} to={path.gate} />
        <Tile label="Open Tickets" value={tickets.data?.total} to={path.help} />
        <Tile label="Coming Bookings" value={reservations.data?.total} to={path.amenities} />
        <Tile label="Households" value={households.data?.total} to={path.households} />
      </div>
      <div className="grid items-start gap-4 lg:grid-cols-2">
        <Card title="At the Gate Now" to={path.gate}>
          <ListView list={waiting} empty="Nobody Is Waiting">
            {(request) => <RequestRow key={request.id} request={request} />}
          </ListView>
        </Card>
        <Card title="Open Tickets" to={path.help}>
          <ListView list={tickets} empty="No Open Tickets">
            {(ticket) => <TicketRow key={ticket.id} ticket={ticket} />}
          </ListView>
        </Card>
        <Card title="Coming Bookings" to={path.amenities}>
          <ListView list={reservations} empty="Nothing Booked">
            {(reservation) => <ReservationRow key={reservation.id} reservation={reservation} />}
          </ListView>
        </Card>
        <Card title="Posts" to={path.posts}>
          <ListView list={posts} empty="No Posts Yet">
            {(post) => <PostRow key={post.id} post={post} />}
          </ListView>
        </Card>
      </div>
    </Page>
  );
};
