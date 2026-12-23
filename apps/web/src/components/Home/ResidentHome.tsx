import { fetchReservations } from "@web/api/routes/amenities";
import { fetchBills } from "@web/api/routes/billing";
import { fetchPosts } from "@web/api/routes/community";
import { fetchPasses } from "@web/api/routes/gate";
import { fetchTickets } from "@web/api/routes/tickets";
import { ReservationRow } from "@web/components/Amenities/ReservationRow";
import { BillRow } from "@web/components/Billing/BillRow";
import { PassRow } from "@web/components/Gate/PassRow";
import { PostRow } from "@web/components/Home/PostRow";
import { membershipLabel } from "@web/components/Households/membership";
import { Page } from "@web/components/Layout/Page";
import { PageHeader } from "@web/components/Layout/PageHeader";
import { Card } from "@web/components/Lists/Card";
import { ListView } from "@web/components/Lists/ListView";
import { TicketRow } from "@web/components/Tickets/TicketRow";
import { useGlance } from "@web/hooks/useGlance";
import path from "@web/routes/path";
import { useSession } from "@web/session/context";
import type { FC } from "react";

export const ResidentHome: FC = () => {
  const { homes } = useSession();
  const posts = useGlance("posts", fetchPosts);
  const passes = useGlance("visitors", fetchPasses);
  const reservations = useGlance("reservations", (wanted, signal) =>
    fetchReservations(true, wanted, signal)
  );
  const bills = useGlance("bills", (wanted, signal) => fetchBills({}, wanted, signal));
  const tickets = useGlance("tickets", (wanted, signal) => fetchTickets({}, wanted, signal));
  return (
    <Page>
      <PageHeader
        title="Home"
        detail={homes.map((home) => `${home.label}, ${membershipLabel(home)}`).join("; ")}
      />
      <div className="grid items-start gap-4 lg:grid-cols-2">
        <Card title="Posts" to={path.posts}>
          <ListView list={posts} empty="No Posts Yet">
            {(post) => <PostRow key={post.id} post={post} />}
          </ListView>
        </Card>
        <Card title="Gate Passes" to={path.passes}>
          <ListView list={passes} empty="No Passes Yet">
            {(pass) => <PassRow key={pass.id} pass={pass} />}
          </ListView>
        </Card>
        <Card title="My Bookings" to={path.amenities}>
          <ListView list={reservations} empty="Nothing Booked">
            {(reservation) => <ReservationRow key={reservation.id} reservation={reservation} />}
          </ListView>
        </Card>
        <Card title="My Bills" to={path.bills}>
          <ListView list={bills} empty="No Bills Yet">
            {(bill) => <BillRow key={bill.id} bill={bill} />}
          </ListView>
        </Card>
        <Card title="My Tickets" to={path.help}>
          <ListView list={tickets} empty="No Tickets">
            {(ticket) => <TicketRow key={ticket.id} ticket={ticket} />}
          </ListView>
        </Card>
      </div>
    </Page>
  );
};
