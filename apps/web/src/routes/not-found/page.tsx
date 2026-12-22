import notFoundIllustration from "@web/assets/images/page-not-found.svg";
import Button from "@web/components/Button/Button";
import { CenteredPage } from "@web/components/Layout/CenteredPage";
import { PageTitle } from "@web/components/Layout/PageTitle";
import path from "@web/routes/path";
import type { FC } from "react";
import { useNavigate } from "react-router-dom";

const NotFoundPage: FC = () => {
  const navigate = useNavigate();
  return (
    <CenteredPage>
      <PageTitle page="Page Not Found" />
      <img src={notFoundIllustration} alt="" className="mx-auto mb-6 h-48 w-auto" />
      <h1 className="page-heading">Page Not Found</h1>
      <Button className="mt-5" onClick={() => navigate(path.home)}>
        Go Home
      </Button>
    </CenteredPage>
  );
};

export default NotFoundPage;
