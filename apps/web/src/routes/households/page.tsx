import { fetchHouseholds } from "@web/api/routes/households";
import Button from "@web/components/Button/Button";
import { Choices } from "@web/components/Form/Choices";
import { HouseholdDetails } from "@web/components/Households/HouseholdDetails";
import { HouseholdDialog } from "@web/components/Households/HouseholdDialog";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { PageHeader } from "@web/components/Layout/PageHeader";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { SplitPage } from "@web/components/Layout/SplitPage";
import { ListView } from "@web/components/Lists/ListView";
import { Pill } from "@web/components/Lists/Pill";
import { Row } from "@web/components/Lists/Row";
import { formatArea } from "@web/format";
import { useList } from "@web/hooks/useList";
import path from "@web/routes/path";
import { type FC, useState } from "react";
import { generatePath, useParams } from "react-router-dom";

type View = "used" | "all";

const VIEWS: { value: View; label: string }[] = [
  { value: "used", label: "In Use" },
  { value: "all", label: "Archived Too" },
];

const HouseholdsPage: FC = () => {
  const { id } = useParams();
  const [view, setView] = useState<View>("used");
  const [isAdding, setIsAdding] = useState(false);
  const households = useList(`households ${view}`, (wanted, signal) =>
    fetchHouseholds(view === "all", wanted, signal)
  );
  return (
    <SplitPage
      back={path.households}
      panel={id && <HouseholdDetails key={id} id={id} onChanged={households.reload} />}
    >
      {!id && <PageTitle page="Households" />}
      <PageHeader
        title="Households"
        detail={households.data && `${households.data.total} in all`}
        actions={
          <>
            <Choices label="Show" value={view} options={VIEWS} onChange={setView} />
            <Button onClick={() => setIsAdding(true)}>
              <LineIcon name="plus" className="size-4" />
              Add Household
            </Button>
          </>
        }
      />
      <ListView list={households} empty="No Households Yet">
        {(household) => (
          <Row
            key={household.id}
            to={generatePath(path.household, { id: household.id })}
            isSelected={household.id === id}
            title={household.label}
            detail={formatArea(household.area)}
            end={household.archivedAt && <Pill tone="plain">Archived</Pill>}
          />
        )}
      </ListView>
      {isAdding && (
        <HouseholdDialog onSaved={households.reload} onClose={() => setIsAdding(false)} />
      )}
    </SplitPage>
  );
};

export default HouseholdsPage;
