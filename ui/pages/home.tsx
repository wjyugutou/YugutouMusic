import { View } from "nsh";
import { CarLayout } from "../car/carLayout";
import { TopBar } from "../components/topBar";
import { DesktopLayout } from "../desktop/desktopLayout";
import { MobileLayout } from "../mobile/mobileLayout";
import type { RouteRenderContext } from "../routes";

export function Home(props: RouteRenderContext) {
  return (
    <View style={{ flex: 1 }}>
      <TopBar store={props.store} layout={props.layout} />
      {props.layout() === "Car" ? (
        <CarLayout store={props.store} />
      ) : props.layout() === "Mobile" ? (
        <MobileLayout store={props.store} />
      ) : (
        <DesktopLayout store={props.store} />
      )}
    </View>
  );
}
