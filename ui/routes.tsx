import type { JSX } from "nsh";
import { NavPage, type NavPageProps } from "nsh/base";
import { Home } from "./pages/home";
import { Setting } from "./pages/setting";
import type { AppStore } from "./store";
import type { AppRoute } from "./store/uiState";
import type { EffectiveLayout } from "./theme/layout";
import { palette } from "./theme/tokens";

export interface RouteRenderContext {
  store: AppStore;
  layout: () => EffectiveLayout;
}

interface RouteEntry {
  testID: string;
  animation?: (ctx: RouteRenderContext) => NavPageProps["animation"];
  component: (props: RouteRenderContext) => JSX.Element;
}

/** 顶层路由映射表：新增页面只需在此注册，无需修改 App.tsx 中的 NavStack。 */
export const ROUTES: Record<AppRoute, RouteEntry> = {
  home: {
    testID: "route-home",
    component: Home,
  },
  settings: {
    testID: "route-settings",
    animation: ({ layout }) => (layout() === "Car" ? "none" : "slide"),
    component: Setting,
  },
};

/** 根据路由名渲染对应的原生 NavPage 容器。 */
export function renderRoutePage(route: AppRoute, ctx: RouteRenderContext): JSX.Element {
  const entry = ROUTES[route];
  const Page = entry.component;
  return (
    <NavPage
      testID={entry.testID}
      headerVisible={false}
      contentBackground={false}
      animation={entry.animation?.(ctx)}
      style={{ flex: 1, backgroundColor: palette().surface }}
    >
      <Page store={ctx.store} layout={ctx.layout} />
    </NavPage>
  );
}
