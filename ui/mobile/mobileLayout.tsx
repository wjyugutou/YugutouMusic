import { Scroll, Text, View } from "nsh";
import { Sheet, Slider } from "nsh/base";
import type { AppStore } from "../store";
import { FoldersPanel } from "../components/folders";
import { LyricsPanel } from "../components/lyricsPanel";
import { ChamferButton, HudCoverFrame } from "../components/primitives";
import { TracksPanel } from "../components/tracks";
import { formatDuration, playModeLabel, trackDisplayTitle } from "../theme/format";
import { playModeIcon, VectorIcon } from "../theme/icons";
import { MOBILE_MINI_BOTTOM_MARGIN, surfaceSafeArea } from "../theme/layout";
import {
  hudTransition,
  palette,
  RADIUS_DEFAULT,
  RADIUS_MD,
  stateTransition,
} from "../theme/tokens";

export interface MobileLayoutProps {
  store: AppStore;
}

/**
 * Android portrait layout:
 * - Horizontal favorite folder capsules + frosted glass folder drawer
 * - Virtualized track list
 * - Floating mini-player bar (artist + playback progress when active; empty hint otherwise)
 * - Full-screen player & lyrics `<Sheet>` + coordinated Android `BackHandler`
 */
export function MobileLayout(props: MobileLayoutProps) {
  const p = () => palette();
  const track = () => props.store.currentTrack();
  const duration = () => Math.max(1, props.store.durationSecs());
  const pos = () => props.store.playback.effectivePositionSecs();
  const insets = () => surfaceSafeArea();

  return (
    <View style={{ flex: 1, backgroundColor: p().surface }}>
      {/* Horizontal folder capsules + right-side drawer trigger */}
      <View
        style={{
          flexDirection: "row",
          alignItems: "center",
          paddingLeft: 10 + insets().left,
          paddingRight: 10 + insets().right,
          paddingVertical: 8,
          gap: 8,
          backgroundColor: p().surfacePanel,
          borderBottomWidth: 1,
          borderBottomColor: p().outline,
          flexShrink: 0,
        }}
      >
        <Scroll horizontal style={{ flex: 1 }} contentStyle={{ gap: 6 }}>
          {props.store.folders().map((folder) => {
            const active = () => props.store.selectedFolderId() === folder.id;
            return (
              <View
                onPress={() => props.store.library.selectFolder(folder.id)}
                hoverStyle={{
                  backgroundColor: active() ? p().primary : p().surfaceHover,
                  borderColor: p().primary,
                }}
                activeStyle={{ scale: 0.95, opacity: 0.84 }}
                style={{
                  paddingHorizontal: 12,
                  paddingVertical: 6,
                  borderRadius: RADIUS_DEFAULT,
                  backgroundColor: active() ? p().primary : p().surfaceCard,
                  borderWidth: 1,
                  borderColor: active() ? p().primary : p().outlineBright,
                  ...stateTransition(140),
                }}
              >
                <Text
                  style={{
                    fontSize: 12.5,
                    fontWeight: active() ? "700" : "500",
                    color: active() ? p().onPrimary : p().onSurfaceHud,
                  }}
                >
                  {folder.title}
                </Text>
              </View>
            );
          })}
        </Scroll>
        <ChamferButton
          icon="MenuOpen"
          size="sm"
          variant="secondary"
          accessibilityLabel="展开全部收藏夹"
          onPress={() => props.store.ui.toggleMobileFolderDrawer()}
        />
      </View>

      {/* Main track list */}
      <View style={{ flex: 1 }}>
        <TracksPanel store={props.store} layout={() => "Mobile"} />
      </View>

      {/* Floating Mini-Player Bar with bottom edge progress */}
      <View
        style={{
          paddingLeft: 12 + insets().left,
          paddingRight: 12 + insets().right,
          paddingTop: 6,
          paddingBottom: MOBILE_MINI_BOTTOM_MARGIN + insets().bottom,
          backgroundColor: p().surface,
          flexShrink: 0,
        }}
      >
        <View
          style={{
            borderRadius: RADIUS_MD,
            backgroundColor: p().surfacePanel,
            borderWidth: 1,
            borderColor: p().outline,
            overflow: "hidden",
          }}
        >
          <View
            style={{
              flexDirection: "row",
              alignItems: "center",
              justifyContent: "space-between",
              paddingHorizontal: 12,
              paddingVertical: 9,
              gap: 10,
            }}
          >
            <View
              onPress={() => props.store.ui.openMobileSheet()}
              style={{ flex: 1, flexDirection: "row", alignItems: "center", gap: 10, minWidth: 0 }}
            >
              <HudCoverFrame src={track()?.cover} size={42} />
              <View style={{ flex: 1, gap: 2, minWidth: 0 }}>
                <Text
                  style={{ fontSize: 13.5, fontWeight: "700", color: p().onSurface, numberOfLines: 1 }}
                >
                  {track() ? trackDisplayTitle(track()!, props.store.cleanTitles()) : "鱼骨头播放器"}
                </Text>
                <Text style={{ fontSize: 11.5, color: p().onSurfaceVariant, numberOfLines: 1 }}>
                  {track()
                    ? `${track()!.artist} · ${formatDuration(pos())}`
                    : "点击展开全屏播放与歌词"}
                </Text>
              </View>
            </View>
            <View style={{ flexDirection: "row", alignItems: "center", gap: 8, flexShrink: 0 }}>
              <ChamferButton
                icon={() => (props.store.isPlaying() ? "Pause" : "PlayArrow")}
                iconSize={20}
                width={36}
                height={36}
                size="sm"
                variant="primary"
                accessibilityLabel={props.store.isPlaying() ? "暂停" : "播放"}
                onPress={() => props.store.playback.togglePlayPause()}
              />
              <View
                accessible
                accessibilityLabel="下一首"
                onPress={() => props.store.playback.nextTrack(false)}
                hoverStyle={{ backgroundColor: p().surfaceHover, scale: 1.08 }}
                activeStyle={{ scale: 0.9, opacity: 0.78 }}
                style={{
                  width: 32,
                  height: 32,
                  borderRadius: RADIUS_DEFAULT,
                  alignItems: "center",
                  justifyContent: "center",
                  ...stateTransition(140),
                }}
              >
                <VectorIcon name="SkipNext" size={20} color={() => p().onSurface} />
              </View>
            </View>
          </View>

          {/* Bottom thin playback progress bar */}
          <View style={{ width: "100%", height: 3, backgroundColor: p().surfaceCard }}>
            <View
              style={{
                width: `${Math.min(100, Math.max(0, (pos() / duration()) * 100))}%`,
                height: 3,
                backgroundColor: p().primary,
              }}
            />
          </View>
        </View>
      </View>

      {/* Frosted glass folder drawer */}
      <Sheet
        open={props.store.ui.showMobileFolderDrawer()}
        side="left"
        closeOnBackdropPress
        closeOnEscape
        onOpenChange={(e) => {
          if (!e.open) props.store.ui.closeMobileFolderDrawer();
        }}
        backdropStyle={{ backgroundColor: p().drawerScrim }}
        popupStyle={{
          width: 300,
          backgroundColor: p().drawerGlass,
          borderRightWidth: 1,
          borderRightColor: p().outlineBright,
          paddingTop: insets().top,
          paddingBottom: insets().bottom,
          paddingLeft: insets().left,
        }}
      >
        <FoldersPanel
          store={props.store}
          compact
          onSelectDone={() => props.store.ui.closeMobileFolderDrawer()}
        />
      </Sheet>

      {/* Full-screen Now Playing & Lyrics Sheet */}
      <Sheet
        open={props.store.ui.showMobileSheet()}
        side="bottom"
        closeOnBackdropPress
        closeOnEscape
        closeOnSwipe
        onOpenChange={(e) => {
          if (!e.open) props.store.ui.closeMobileSheet();
        }}
        backdropStyle={{ backgroundColor: p().drawerScrim }}
        popupStyle={{
          height: "92%",
          backgroundColor: p().surface,
          borderTopWidth: 1,
          borderTopColor: p().primary,
          paddingTop: 18,
          paddingLeft: 18 + insets().left,
          paddingRight: 18 + insets().right,
          paddingBottom: 18 + insets().bottom,
          gap: 14,
        }}
      >
        {/* Sheet Header */}
        <View style={{ flexDirection: "row", alignItems: "center", justifyContent: "space-between" }}>
          <ChamferButton
            icon="ChevronDown"
            size="sm"
            variant="ghost"
            accessibilityLabel="收起全屏播放"
            onPress={() => props.store.ui.closeMobileSheet()}
          />
          <View style={{ alignItems: "center" }}>
            <Text style={{ fontSize: 10, fontWeight: "700", color: p().onSurfaceVariant }}>
              PLAYING FROM
            </Text>
            <Text style={{ fontSize: 13.5, fontWeight: "700", color: p().onSurface }}>
              {props.store.ui.showMobileLyrics()
                ? "全屏同步歌词"
                : props.store.library.selectedFolder()?.title ?? "正在播放"}
            </Text>
          </View>
          <ChamferButton
            icon="Lyrics"
            size="sm"
            variant={props.store.ui.showMobileLyrics() ? "primary" : "secondary"}
            accessibilityLabel="切换封面或歌词"
            onPress={() => props.store.ui.toggleMobileLyrics()}
          />
        </View>

        {/* Body: Cover OR Synced Lyrics */}
        {props.store.ui.showMobileLyrics() ? (
          <View style={{ flex: 1 }}>
            <LyricsPanel store={props.store} variant="mobile" />
          </View>
        ) : (
          <View style={{ flex: 1, alignItems: "center", justifyContent: "center", gap: 16 }}>
            <View
              style={{
                scale: props.store.isPlaying() ? 1 : 0.94,
                ...hudTransition(260),
              }}
            >
              <HudCoverFrame src={track()?.cover} size={268} showCrosshairs />
            </View>
            <View style={{ alignItems: "center", gap: 4 }}>
              <Text
                style={{
                  fontSize: 18,
                  fontWeight: "700",
                  color: p().onSurface,
                  textAlign: "center",
                  numberOfLines: 2,
                }}
              >
                {track() ? trackDisplayTitle(track()!, props.store.cleanTitles()) : "尚未播放曲目"}
              </Text>
              <Text style={{ fontSize: 13.5, color: p().onSurfaceVariant }}>
                {track()
                  ? `${track()!.artist}${track()!.bvid ? ` · ${track()!.bvid}` : ""}`
                  : "B站收藏夹音乐"}
              </Text>
            </View>
          </View>
        )}

        {/* Progress slider + Transport controls */}
        <View style={{ gap: 10 }}>
          <View style={{ flexDirection: "row", alignItems: "center", gap: 8 }}>
            <Text style={{ width: 42, fontSize: 11.5, color: p().onSurfaceVariant }}>
              {formatDuration(pos())}
            </Text>
            <Slider
              value={Math.min(pos(), duration())}
              min={0}
              max={duration()}
              step={1}
              style={{ flex: 1 }}
              trackStyle={{ height: 22, justifyContent: "center" }}
              indicatorStyle={{ height: 4, borderRadius: 0, backgroundColor: p().surfaceCard }}
              rangeStyle={{ height: 4, borderRadius: 0, backgroundColor: p().primary }}
              thumbStyle={{
                width: 6,
                height: 14,
                borderRadius: 0,
                backgroundColor: p().primary,
                ...stateTransition(120),
              }}
              onChange={(e) => {
                const v = Array.isArray(e.value) ? e.value[0] : e.value;
                props.store.ui.setScrubPreviewSecs(Math.floor(v));
              }}
              onChangeEnd={(e) => {
                const v = Array.isArray(e.value) ? e.value[0] : e.value;
                props.store.playback.seekTo(Math.floor(v));
              }}
            />
            <Text style={{ width: 42, fontSize: 11.5, color: p().onSurfaceVariant, textAlign: "right" }}>
              {formatDuration(props.store.durationSecs())}
            </Text>
          </View>

          <View style={{ flexDirection: "row", alignItems: "center", justifyContent: "space-around" }}>
            <View onPress={() => props.store.cyclePlayMode()} style={{ padding: 8 }}>
              <VectorIcon
                name={() => playModeIcon(props.store.playMode())}
                size={20}
                color={() => p().onSurfaceVariant}
              />
            </View>
            <ChamferButton
              icon="SkipPrevious"
              size="md"
              variant="secondary"
              onPress={() => props.store.playback.prevTrack()}
            />
            <ChamferButton
              icon={() => (props.store.isPlaying() ? "Pause" : "PlayArrow")}
              size="lg"
              variant="primary"
              onPress={() => props.store.playback.togglePlayPause()}
            />
            <ChamferButton
              icon="SkipNext"
              size="md"
              variant="secondary"
              onPress={() => props.store.playback.nextTrack(false)}
            />
            <Text style={{ fontSize: 11.5, color: p().onSurfaceVariant }}>
              {playModeLabel(props.store.playMode())}
            </Text>
          </View>
        </View>
      </Sheet>
    </View>
  );
}
