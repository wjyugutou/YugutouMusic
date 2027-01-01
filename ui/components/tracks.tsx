import { List, Text, View } from "nsh";
import { Input } from "nsh/base";
import type { TrackDto } from "yugutou-music-native";
import type { AppStore } from "../store";
import { formatDuration, trackCacheKey } from "../theme/format";
import { VectorIcon } from "../theme/icons";
import { getLayoutMetrics, type EffectiveLayout } from "../theme/layout";
import { palette, RADIUS_DEFAULT, stateTransition } from "../theme/tokens";
import { ChamferButton, EmptyStateCard, TacticalBadge } from "./primitives";
import {
  CarTrackRow,
  DESKTOP_INDEX_W,
  DESKTOP_SOURCE_W,
  DesktopTrackRow,
  MobileTrackRow,
} from "./trackRows";

export interface TracksPanelProps {
  store: AppStore;
  layout: () => EffectiveLayout;
  /** 隐藏搜索输入框（车机驾驶 HUD 强制开启）。 */
  hideSearch?: boolean;
  /** 隐藏顶部工具栏（车机模式下收藏夹标签栏直接位于曲目列表上方）。 */
  hideToolbar?: boolean;
  onTrackPressed?: (track: TrackDto) => void;
}

/** 适配桌面端、移动端与车机 HUD 密度层级的虚拟化 `<List>` 曲目列表。 */
export function TracksPanel(props: TracksPanelProps) {
  const p = () => palette();
  const metrics = () => getLayoutMetrics(props.layout());
  const isCar = () => props.layout() === "Car";
  const isDesktop = () => props.layout() === "Desktop";
  const isMobile = () => props.layout() === "Mobile";
  const tracks = () => props.store.library.filteredTracks();
  const folder = () => props.store.library.selectedFolder();
  const totalDurationSecs = () =>
    tracks().reduce((sum, t) => sum + (t.durationSecs > 0 ? t.durationSecs : 0), 0);

  const isTrackCached = (t: TrackDto) => {
    const keys = props.store.cachedKeys();
    return (
      keys.has(trackCacheKey(t.bvid, t.cid)) ||
      (t.cid === 0 && keys.has(trackCacheKey(t.bvid, 0)))
    );
  };

  const cachedTrackCount = () => tracks().filter(isTrackCached).length;

  return (
    <View
      style={{
        flex: 1,
        backgroundColor: p().surface,
        paddingHorizontal: isCar() ? 14 : isDesktop() ? 16 : 0,
        paddingTop: isCar() ? 8 : isDesktop() ? 14 : 6,
        paddingBottom: 0,
        gap: isDesktop() ? 10 : isCar() ? 8 : 4,
      }}
    >
      {/* 工具栏：桌面端完整顶栏 / 移动端紧凑统计栏 / 车机端隐藏 */}
      {!props.hideToolbar && isDesktop() ? (
        <View
          style={{
            flexDirection: "row",
            alignItems: "center",
            justifyContent: "space-between",
            gap: 12,
            flexShrink: 0,
          }}
        >
          <View style={{ flex: 1, gap: 3, minWidth: 0 }}>
            <View style={{ flexDirection: "row", alignItems: "center", gap: 8 }}>
              <Text
                style={{
                  fontSize: metrics().toolbarTitleSize,
                  fontWeight: "700",
                  color: p().onSurface,
                  numberOfLines: 1,
                  flexShrink: 1,
                }}
              >
                {folder()?.title ?? "曲目列表"}
              </Text>
              {folder() ? <TacticalBadge label="SYNCED" tone="secondary" /> : null}
            </View>
            <Text style={{ fontSize: 11.5, color: p().onSurfaceVariant, numberOfLines: 1 }}>
              {tracks().length > 0
                ? `${tracks().length} TRACKS · ${formatDuration(totalDurationSecs())} · ${props.store.statusMessage()}`
                : props.store.statusMessage()}
            </Text>
          </View>

          <View style={{ flexDirection: "row", alignItems: "center", gap: 8, flexShrink: 0 }}>
            {folder() ? (
              <ChamferButton
                icon="Refresh"
                iconSize={16}
                size="sm"
                variant="secondary"
                disabled={props.store.loadingFolder()}
                accessibilityLabel="刷新当前收藏夹"
                onPress={() => props.store.library.refreshSelectedFolder()}
              />
            ) : null}
            <ChamferButton
              label="全部播放"
              icon="PlayArrow"
              iconSize={15}
              variant="primary"
              size="sm"
              disabled={tracks().length === 0}
              onPress={() => props.store.playback.playAllFromStart()}
            />
          </View>
        </View>
      ) : !props.hideToolbar && isMobile() ? (
        <View
          style={{
            flexDirection: "row",
            alignItems: "center",
            justifyContent: "space-between",
            paddingHorizontal: 14,
            paddingVertical: 6,
            borderBottomWidth: 1,
            borderBottomColor: p().outline,
            flexShrink: 0,
          }}
        >
          <View style={{ flexDirection: "row", alignItems: "center", gap: 6, flexShrink: 1 }}>
            <Text style={{ fontSize: 11.5, fontWeight: "600", color: p().onSurfaceVariant }}>
              {`${tracks().length} TRACKS`}
            </Text>
            <Text style={{ fontSize: 11.5, color: p().outlineBright }}>·</Text>
            <Text style={{ fontSize: 11.5, fontWeight: "600", color: p().primary }}>
              {`${cachedTrackCount()} 已缓存`}
            </Text>
          </View>

          <View style={{ flexDirection: "row", alignItems: "center", gap: 6, flexShrink: 0 }}>
            {folder() ? (
              <View
                accessible
                accessibilityLabel="刷新当前收藏夹"
                onPress={
                  props.store.loadingFolder()
                    ? undefined
                    : () => props.store.library.refreshSelectedFolder()
                }
                hoverStyle={
                  props.store.loadingFolder() ? undefined : { scale: 1.08, opacity: 0.9 }
                }
                activeStyle={
                  props.store.loadingFolder() ? undefined : { scale: 0.92, opacity: 0.78 }
                }
                style={{
                  paddingHorizontal: 6,
                  paddingVertical: 4,
                  borderRadius: RADIUS_DEFAULT,
                  alignItems: "center",
                  justifyContent: "center",
                  opacity: props.store.loadingFolder() ? 0.45 : 1,
                  flexShrink: 0,
                  ...stateTransition(140),
                }}
              >
                <VectorIcon name="Refresh" size={16} color={() => p().onSurfaceVariant} />
              </View>
            ) : null}

            <View
              accessible
              accessibilityLabel="全部播放"
              onPress={
                tracks().length === 0 ? undefined : () => props.store.playback.playAllFromStart()
              }
              hoverStyle={tracks().length === 0 ? undefined : { scale: 1.04, opacity: 0.9 }}
              activeStyle={tracks().length === 0 ? undefined : { scale: 0.94, opacity: 0.78 }}
              style={{
                flexDirection: "row",
                alignItems: "center",
                gap: 4,
                paddingHorizontal: 6,
                paddingVertical: 3,
                opacity: tracks().length === 0 ? 0.45 : 1,
                flexShrink: 0,
                ...stateTransition(140),
              }}
            >
              <VectorIcon name="PlayArrow" size={15} color={() => p().primary} />
              <Text style={{ fontSize: 12, fontWeight: "600", color: p().primary }}>
                全部播放
              </Text>
            </View>
          </View>
        </View>
      ) : null}

      {/* 移动端可展开全宽搜索栏 */}
      {isMobile() && !props.hideSearch && props.store.ui.showMobileSearch() ? (
        <View
          style={{
            flexDirection: "row",
            alignItems: "center",
            gap: 8,
            height: 36,
            marginHorizontal: 12,
            marginVertical: 4,
            paddingHorizontal: 10,
            borderRadius: RADIUS_DEFAULT,
            borderWidth: 1,
            borderColor: p().primary,
            backgroundColor: p().surfacePanel,
            flexShrink: 0,
          }}
        >
          <VectorIcon name="Search" size={16} color={() => p().primary} />
          <Input
            value={props.store.ui.searchQuery()}
            placeholder="搜索歌名、歌手、BV号..."
            onChange={(e) => props.store.ui.setSearchQuery(e.value)}
            style={{
              flex: 1,
              color: p().onSurface,
              placeholderColor: p().onSurfaceVariant,
              fontSize: 13,
            }}
          />
          {props.store.ui.searchQuery().length > 0 ? (
            <View
              onPress={() => props.store.ui.setSearchQuery("")}
              accessibilityLabel="清空搜索"
              style={{ padding: 4 }}
            >
              <VectorIcon name="Close" size={14} color={() => p().onSurfaceVariant} />
            </View>
          ) : null}
        </View>
      ) : null}

      {/* 桌面端表头列 */}
      {isDesktop() && tracks().length > 0 ? (
        <View
          style={{
            flexDirection: "row",
            alignItems: "center",
            paddingLeft: metrics().rowPx + 3,
            paddingRight: metrics().rowPx,
            paddingVertical: 6,
            gap: metrics().rowGap,
            borderBottomWidth: 1,
            borderBottomColor: p().outline,
            flexShrink: 0,
          }}
        >
          <Text
            style={{
              width: DESKTOP_INDEX_W,
              fontSize: 10.5,
              fontWeight: "700",
              color: p().onSurfaceVariant,
              textAlign: "center",
            }}
          >
            #
          </Text>
          <Text style={{ flex: 1, fontSize: 10.5, fontWeight: "700", color: p().onSurfaceVariant }}>
            曲目 / 艺人
          </Text>
          <Text
            style={{
              width: DESKTOP_SOURCE_W,
              fontSize: 10.5,
              fontWeight: "700",
              color: p().onSurfaceVariant,
            }}
          >
            标签与来源
          </Text>
          <Text
            style={{
              width: metrics().durationW,
              fontSize: 10.5,
              fontWeight: "700",
              color: p().onSurfaceVariant,
              textAlign: "right",
            }}
          >
            时长
          </Text>
        </View>
      ) : null}

      {/* 原生虚拟化 List */}
      <List
        each={tracks()}
        keyExtractor={(item) => item.id}
        estimatedItemSize={isCar() ? 80 : isDesktop() ? 52 : 62}
        style={{ flex: 1 }}
        contentStyle={{
          gap: isCar() ? 8 : 0,
          paddingBottom: isCar() ? 16 : 8,
        }}
        empty={() => (
          <View style={{ padding: 16 }}>
            <EmptyStateCard
              icon="MusicNote"
              title={props.store.loadingFolder() ? "正在同步收藏夹..." : "暂无可播曲目"}
              subtitle={
                props.store.loadingFolder()
                  ? "请稍候，首屏就绪后即可播放"
                  : "选择或导入一个 B站收藏夹即可开始聆听"
              }
            />
          </View>
        )}
      >
        {(item, index) => {
          const isCurrent = () => props.store.currentTrackId() === item().id;
          const isCached = () => isTrackCached(item());

          if (isCar()) {
            return (
              <CarTrackRow
                store={props.store}
                item={item}
                index={index}
                isCurrent={isCurrent}
                isCached={isCached}
                metrics={metrics}
                onTrackPressed={props.onTrackPressed}
              />
            );
          }

          if (isMobile()) {
            return (
              <MobileTrackRow
                store={props.store}
                item={item}
                index={index}
                isCurrent={isCurrent}
                isCached={isCached}
                metrics={metrics}
                onTrackPressed={props.onTrackPressed}
              />
            );
          }

          return (
            <DesktopTrackRow
              store={props.store}
              item={item}
              index={index}
              isCurrent={isCurrent}
              isCached={isCached}
              metrics={metrics}
              onTrackPressed={props.onTrackPressed}
            />
          );
        }}
      </List>
    </View>
  );
}
