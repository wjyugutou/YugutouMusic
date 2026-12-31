import { View } from "nsh";
import { AccountPanel } from "../components/account";
import { TopBar } from "../components/topBar";
import { MobileSettingsPanel } from "../mobile/mobileSettings";
import type { RouteRenderContext } from "../routes";

export function Setting(props: RouteRenderContext) {
  return (
    <View style={{ flex: 1 }}>
      {props.layout() === "Mobile" ? (
        <MobileSettingsPanel store={props.store} layout={props.layout} />
      ) : (
        <>
          <TopBar store={props.store} layout={props.layout} inSettings />
          <AccountPanel store={props.store} layout={props.layout} />
        </>
      )}
    </View>
  );
}
