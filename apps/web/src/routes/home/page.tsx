import { AdminHome } from "@web/components/Home/AdminHome";
import { GateDesk } from "@web/components/Home/GateDesk";
import { ResidentHome } from "@web/components/Home/ResidentHome";
import { PageTitle } from "@web/components/Layout/PageTitle";
import path from "@web/routes/path";
import { useSession } from "@web/session/context";
import type { FC } from "react";
import { Navigate } from "react-router-dom";

const HomePage: FC = () => {
  const { isOnCommittee, isMaintenance, isGate, isResident } = useSession();
  if (isMaintenance && !isResident) {
    return <Navigate to={path.help} replace />;
  }
  const residentOrCommittee = isOnCommittee ? <AdminHome /> : <ResidentHome />;
  return (
    <>
      <PageTitle />
      {isGate ? <GateDesk /> : residentOrCommittee}
    </>
  );
};

export default HomePage;
