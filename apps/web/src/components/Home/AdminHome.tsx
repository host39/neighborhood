import { fetchReservations } from "@web/api/routes/amenities";
import { fetchBillingSummary, fetchBills } from "@web/api/routes/billing";
import { fetchPosts } from "@web/api/routes/community";
import { fetchRequests } from "@web/api/routes/gate";
import { fetchTickets } from "@web/api/routes/tickets";
import { ReservationRow } from "@web/components/Amenities/ReservationRow";
import { BillRow } from "@web/components/Billing/BillRow";
import { RequestRow } from "@web/components/Gate/RequestRow";
import { PostRow } from "@web/components/Home/PostRow";
import { Tile } from "@web/components/Home/Tile";
import { Page } from "@web/components/Layout/Page";
import { PageHeader } from "@web/components/Layout/PageHeader";
import { Card } from "@web/components/Lists/Card";
import { ListView } from "@web/components/Lists/ListView";
import { TicketRow } from "@web/components/Tickets/TicketRow";
import { formatMoney } from "@web/format";
import { useGlance } from "@web/hooks/useGlance";
import { useRemote } from "@web/hooks/useRemote";
import { useLive } from "@web/live/events";
import path from "@web/routes/path";
import { useSession } from "@web/session/context";
import type { FC } from "react";

const count = (total?: number) => total?.toLocaleString();

/** The money of this month. Before the first rate there is none. */
const MoneyTiles: FC = () => {
  const { data: summary, isLoading } = useRemote("summary", fetchBillingSummary, useLive("bills"));
  if (!summary) {
    return <Tile label="Billing" value={isLoading ? undefined : "No Rate Yet"} to={path.bills} />;
  }
  const money = (amount: number) => formatMoney(amount, summary.currency);
  return (
    <>
      <Tile
        label="Collected for This Month"
        value={money(summary.collected)}
        detail={`Of ${money(summary.billed)} Billed`}
        to={path.bills}
      />
      <Tile
        label="Overdue"
        value={summary.overdueHomes === 1 ? "1 Home" : `${count(summary.overdueHomes)} Homes`}
        detail={summary.overdueHomes > 0 ? `${money(summary.overdueAmount)} in All` : undefined}
        isAlarming={summary.overdueHomes > 0}
        to={path.bills}
      />
    </>
  );
};

/** Who is at the gate now, which administrators see and the committee does not. */
const GateCard: FC = () => {
  const waiting = useGlance("visitors", (wanted, signal) => fetchRequests(true, wanted, signal));
  return (
    <Card title="At the Gate Now" to={path.gate}>
      <ListView list={waiting} empty="Nobody Is Waiting">
        {(request) => <RequestRow key={request.id} request={request} />}
      </ListView>
    </Card>
  );
};

/** The home page of administrators and committee members. */
export const AdminHome: FC = () => {
  const { isAdministrator } = useSession();
  const tickets = useGlance("tickets", (wanted, signal) =>
    fetchTickets({ status: "unresolved" }, wanted, signal)
  );
  const overdue = useGlance("bills", (wanted, signal) =>
    fetchBills({ standing: "overdue" }, wanted, signal)
  );
  const reservations = useGlance("reservations", (wanted, signal) =>
    fetchReservations(true, wanted, signal)
  );
  const posts = useGlance("posts", fetchPosts);
  return (
    <Page>
      <PageHeader title="Home" />
      <div className="mb-4 grid grid-cols-2 gap-4 lg:grid-cols-4">
        <MoneyTiles />
        <Tile label="Open Tickets" value={count(tickets.data?.total)} to={path.help} />
        <Tile label="Coming Bookings" value={count(reservations.data?.total)} to={path.amenities} />
      </div>
      <div className="grid items-start gap-4 lg:grid-cols-2">
        {isAdministrator && <GateCard />}
        <Card title="Open Tickets" to={path.help}>
          <ListView list={tickets} empty="No Open Tickets">
            {(ticket) => <TicketRow key={ticket.id} ticket={ticket} />}
          </ListView>
        </Card>
        <Card title="Overdue Bills" to={path.bills}>
          <ListView list={overdue} empty="Nothing Overdue">
            {(bill) => <BillRow key={bill.id} bill={bill} />}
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
