import icon from "@web/assets/images/neighborhood-icon.svg";

export function AppLoading() {
  return (
    <div role="status" className="flex min-h-dvh items-center justify-center">
      <img src={icon} alt="Opening Neighborhood" className="size-14 motion-safe:animate-pulse" />
    </div>
  );
}
