import { AdminHome } from "@web/components/Home/AdminHome";
import { GateDesk } from "@web/components/Home/GateDesk";
import { ResidentHome } from "@web/components/Home/ResidentHome";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { useSession } from "@web/session/context";
import type { FC } from "react";

const HomePage: FC = () => {
  const { isAdministrator, isGate } = useSession();
  const residentOrAdmin = isAdministrator ? <AdminHome /> : <ResidentHome />;
  return (
    <>
      <PageTitle />
      {isGate ? <GateDesk /> : residentOrAdmin}
    </>
  );
};

export default HomePage;
