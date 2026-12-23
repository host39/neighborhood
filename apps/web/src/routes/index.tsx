import { AppShell } from "@web/components/Shell/AppShell";
import AccountsPage from "@web/routes/accounts/page";
import AmenitiesPage from "@web/routes/amenities/page";
import BillsPage from "@web/routes/bills/page";
import BillingSettingsPage from "@web/routes/bills/settings/page";
import CheckPage from "@web/routes/check/page";
import DirectoryPage from "@web/routes/directory/page";
import ExpectedPage from "@web/routes/gate/expected/page";
import GatePage from "@web/routes/gate/page";
import GateSettingsPage from "@web/routes/gate/settings/page";
import HelpPage from "@web/routes/help/page";
import HomePage from "@web/routes/home/page";
import HouseholdsPage from "@web/routes/households/page";
import NotFoundPage from "@web/routes/not-found/page";
import NotificationsPage from "@web/routes/notifications/page";
import PassesPage from "@web/routes/passes/page";
import path from "@web/routes/path";
import PostsPage from "@web/routes/posts/page";
import SettingsPage from "@web/routes/settings/page";
import VisitorPage from "@web/routes/visitor/page";
import { useSession } from "@web/session/context";
import { Route, Routes } from "react-router-dom";

/** The pages of each role. The others do not exist for it, and the server refuses them too. */
export function AppRouter() {
  const { isAdministrator, isOnCommittee, isGate, isResident } = useSession();
  return (
    <AppShell>
      <Routes>
        <Route path={path.home} element={<HomePage />} />
        <Route path={path.visitor} element={<VisitorPage />} />
        <Route path={path.notifications} element={<NotificationsPage />} />
        <Route path={path.settings} element={<SettingsPage />} />
        {(isAdministrator || isGate) && (
          <>
            <Route path={path.gate} element={<GatePage />} />
            <Route path={path.expected} element={<ExpectedPage />} />
            <Route path={path.checkPass} element={<CheckPage />} />
          </>
        )}
        {isAdministrator && (
          <>
            <Route path={path.households} element={<HouseholdsPage />} />
            <Route path={path.household} element={<HouseholdsPage />} />
            <Route path={path.billingSettings} element={<BillingSettingsPage />} />
            <Route path={path.accounts} element={<AccountsPage />} />
          </>
        )}
        {isOnCommittee && <Route path={path.gateSettings} element={<GateSettingsPage />} />}
        {isResident && <Route path={path.passes} element={<PassesPage />} />}
        {!isGate && (
          <>
            <Route path={path.help} element={<HelpPage />} />
            <Route path={path.ticket} element={<HelpPage />} />
          </>
        )}
        {(isResident || isOnCommittee) && (
          <>
            <Route path={path.bills} element={<BillsPage />} />
            <Route path={path.bill} element={<BillsPage />} />
            <Route path={path.amenities} element={<AmenitiesPage />} />
            <Route path={path.amenity} element={<AmenitiesPage />} />
            <Route path={path.directory} element={<DirectoryPage />} />
            <Route path={path.neighbor} element={<DirectoryPage />} />
            <Route path={path.posts} element={<PostsPage />} />
          </>
        )}
        <Route path={path.notFound} element={<NotFoundPage />} />
      </Routes>
    </AppShell>
  );
}
