import { Text, View } from "nsh";
import { Slider } from "nsh/base";
import type { AppStore } from "../store";
import { FoldersPanel } from "../components/folders";
import { LyricsPanel } from "../components/lyricsPanel";
import { ChamferButton, HudCoverFrame, TacticalBadge } from "../components/primitives";
import { TracksPanel } from "../components/tracks";
import { formatDuration, playModeLabel, trackDisplayTitle } from "../theme/format";
import { VectorIcon } from "../theme/icons";
import {
  DESKTOP_LYRICS_WIDTH,
  DESKTOP_PLAYER_BAR_HEIGHT,
  DESKTOP_SIDEBAR_WIDTH,
} from "../theme/layout";
import {
  hudTransition,
  palette,
  RADIUS_DEFAULT,
  stateTransition,
} from "../theme/tokens";

export interface DesktopLayoutProps {
  store: AppStore;
}

/** Windows/macOS/Linux 3-column workbench + 84px docked Cyber-HUD bottom transport bar. */
export function DesktopLayout(props: DesktopLayoutProps) {
  const p = () => palette();
  const track = () => props.store.currentTrack();
  const duration = () => Math.max(1, props.store.durationSecs());
  const pos = () => props.store.playback.effectivePositionSecs();
  const isShuffle = () => props.store.playMode() === "Shuffle";
  const isRepeatActive = () =>
    props.store.playMode() === "LoopAll" || props.store.playMode() === "LoopOne";

  return (
    <View style={{ flex: 1, backgroundColor: p().surface }}>
      {/* Main 3-column body */}
      <View style={{ flex: 1, flexDirection: "row" }}>
        {/* Left: Favorites sidebar */}
        <View
          style={{
            width: DESKTOP_SIDEBAR_WIDTH,
            borderRightWidth: 1,
            borderRightColor: p().outline,
            flexShrink: 0,
          }}
        >
          <FoldersPanel store={props.store} />
        </View>

        {/* Center: Virtualized track list */}
        <View style={{ flex: 1 }}>
          <TracksPanel store={props.store} layout={() => "Desktop"} />
        </View>

        {/* Right: Collapsible synced lyrics column */}
        {props.store.ui.showLyricsDrawer() ? (
          <View
            style={{
              width: DESKTOP_LYRICS_WIDTH,
              borderLeftWidth: 1,
              borderLeftColor: p().outline,
              flexShrink: 0,
            }}
          >
            <LyricsPanel store={props.store} variant="desktop" />
          </View>
        ) : null}
      </View>

      {/* Docked bottom global transport bar with visible full-width top progress track */}
      <View
        style={{
          height: DESKTOP_PLAYER_BAR_HEIGHT,
          backgroundColor: p().surfacePanel,
          borderTopWidth: 1,
          borderTopColor: p().outline,
          flexShrink: 0,
        }}
      >
        {/* Full-width top seek bar + scrub timestamp preview tooltip */}
        <View style={{ width: "100%", height: 12, justifyContent: "center", position: "relative" }}>
          {props.store.ui.scrubPreviewSecs() !== null ? (
            <View
              style={{
                position: "absolute",
                top: -28,
                left: `${Math.min(94, Math.max(2, (pos() / duration()) * 100))}%`,
                paddingHorizontal: 8,
                paddingVertical: 3,
                borderRadius: RADIUS_DEFAULT,
                backgroundColor: p().surfacePanel,
                borderWidth: 1,
                borderColor: p().primary,
                boxShadow: p().primaryGlow,
                pointerEvents: "none",
                ...hudTransition(120),
              }}
            >
              <Text style={{ fontSize: 11, fontWeight: "700", color: p().primary }}>
                {formatDuration(props.store.ui.scrubPreviewSecs() ?? pos())}
              </Text>
            </View>
          ) : null}
          <Slider
            value={Math.min(pos(), duration())}
            min={0}
            max={duration()}
            step={1}
            style={{ width: "100%" }}
            trackStyle={{ height: 14, justifyContent: "center" }}
            indicatorStyle={{ height: 3, borderRadius: 0, backgroundColor: p().surfaceCard }}
            rangeStyle={{ height: 3, borderRadius: 0, backgroundColor: p().primary }}
            thumbStyle={{
              width: 4,
              height: 12,
              borderRadius: 0,
              backgroundColor: p().primary,
              boxShadow: p().primaryGlow,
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
        </View>

        <View
          style={{
            flex: 1,
            paddingHorizontal: 18,
            paddingBottom: 4,
            flexDirection: "row",
            alignItems: "center",
            justifyContent: "space-between",
            gap: 16,
          }}
        >
          {/* Left: Now playing info with subtle cover play-state scale */}
          <View style={{ width: 290, flexDirection: "row", alignItems: "center", gap: 10, flexShrink: 0 }}>
            <View
              style={{
                scale: props.store.isPlaying() ? 1 : 0.94,
                ...hudTransition(260),
              }}
            >
              <HudCoverFrame src={track()?.cover} size={46} showCrosshairs />
            </View>
            <View style={{ flex: 1, gap: 3, minWidth: 0 }}>
              <Text
                style={{ fontSize: 13.5, fontWeight: "700", color: p().onSurface, numberOfLines: 1 }}
              >
                {track() ? trackDisplayTitle(track()!, props.store.cleanTitles()) : "尚未播放曲目"}
              </Text>
              <View style={{ flexDirection: "row", alignItems: "center", gap: 8 }}>
                <Text
                  style={{ fontSize: 11.5, color: p().onSurfaceVariant, flexShrink: 1, numberOfLines: 1 }}
                >
                  {track()?.artist ?? "选择收藏夹开始播放"}
                </Text>
                <Text style={{ fontSize: 11, fontWeight: "600", color: p().primary }}>
                  {`${formatDuration(pos())} / ${formatDuration(props.store.durationSecs())}`}
                </Text>
              </View>
            </View>
          </View>

          {/* Center: Clean borderless transport controls matching design */}
          <View style={{ flexDirection: "row", alignItems: "center", gap: 18 }}>
            <View
              accessible
              accessibilityLabel="随机播放"
              onPress={() => props.store.toggleShuffle()}
              hoverStyle={{ backgroundColor: p().surfaceHover, scale: 1.1 }}
              activeStyle={{ scale: 0.9, opacity: 0.78 }}
              style={{ padding: 6, borderRadius: RADIUS_DEFAULT, ...stateTransition(140) }}
            >
              <VectorIcon
                name="Shuffle"
                size={16}
                color={() => (isShuffle() ? p().primary : p().onSurfaceVariant)}
              />
            </View>

            <View
              accessible
              accessibilityLabel="上一首"
              onPress={props.store.hasTracks() ? () => props.store.playback.prevTrack() : undefined}
              hoverStyle={props.store.hasTracks() ? { backgroundColor: p().surfaceHover, scale: 1.1 } : undefined}
              activeStyle={props.store.hasTracks() ? { scale: 0.9, opacity: 0.78 } : undefined}
              style={{
                padding: 6,
                borderRadius: RADIUS_DEFAULT,
                opacity: props.store.hasTracks() ? 1 : 0.4,
                ...stateTransition(140),
              }}
            >
              <VectorIcon name="SkipPrevious" size={20} color={() => p().onSurface} />
            </View>

            <ChamferButton
              icon={() => (props.store.isPlaying() ? "Pause" : "PlayArrow")}
              iconSize={20}
              width={36}
              height={36}
              size="sm"
              variant="primary"
              accessibilityLabel={props.store.isPlaying() ? "暂停" : "播放"}
              disabled={!props.store.hasTracks()}
              onPress={() => props.store.playback.togglePlayPause()}
            />

            <View
              accessible
              accessibilityLabel="下一首"
              onPress={
                props.store.hasTracks() ? () => props.store.playback.nextTrack(false) : undefined
              }
              hoverStyle={props.store.hasTracks() ? { backgroundColor: p().surfaceHover, scale: 1.1 } : undefined}
              activeStyle={props.store.hasTracks() ? { scale: 0.9, opacity: 0.78 } : undefined}
              style={{
                padding: 6,
                borderRadius: RADIUS_DEFAULT,
                opacity: props.store.hasTracks() ? 1 : 0.4,
                ...stateTransition(140),
              }}
            >
              <VectorIcon name="SkipNext" size={20} color={() => p().onSurface} />
            </View>

            <View
              accessible
              accessibilityLabel={`循环模式：${playModeLabel(props.store.playMode())}`}
              onPress={() => props.store.cycleRepeatMode()}
              hoverStyle={{ backgroundColor: p().surfaceHover, scale: 1.1 }}
              activeStyle={{ scale: 0.9, opacity: 0.78 }}
              style={{ padding: 6, borderRadius: RADIUS_DEFAULT, ...stateTransition(140) }}
            >
              <VectorIcon
                name={() => (props.store.playMode() === "LoopOne" ? "RepeatOne" : "Repeat")}
                size={16}
                color={() => (isRepeatActive() ? p().primary : p().onSurfaceVariant)}
              />
            </View>
          </View>

          {/* Right: Quality badge + volume + lyrics drawer toggle */}
          <View
            style={{
              width: 240,
              flexDirection: "row",
              alignItems: "center",
              justifyContent: "flex-end",
              gap: 10,
              flexShrink: 0,
            }}
          >
            {props.store.qualityLabel() ? (
              <TacticalBadge label={props.store.qualityLabel()} tone="secondary" />
            ) : null}

            <View
              accessible
              onPress={() => props.store.playback.toggleMute()}
              accessibilityLabel="静音或取消静音"
              hoverStyle={{ backgroundColor: p().surfaceHover, scale: 1.08 }}
              activeStyle={{ scale: 0.9, opacity: 0.78 }}
              style={{ padding: 5, borderRadius: RADIUS_DEFAULT, ...stateTransition(120) }}
            >
              <VectorIcon
                name={() => (props.store.volume() <= 0.001 ? "VolumeOff" : "VolumeUp")}
                size={16}
                color={() => p().onSurfaceVariant}
              />
            </View>

            <Slider
              value={Math.round(props.store.volume() * 100)}
              min={0}
              max={100}
              step={1}
              style={{ width: 96 }}
              trackStyle={{ height: 18, justifyContent: "center" }}
              indicatorStyle={{ height: 4, borderRadius: 0, backgroundColor: p().surfaceCard }}
              rangeStyle={{ height: 4, borderRadius: 0, backgroundColor: p().primary }}
              thumbStyle={{
                width: 4,
                height: 10,
                borderRadius: 0,
                backgroundColor: p().primary,
                ...stateTransition(120),
              }}
              onChange={(e) => {
                const v = Array.isArray(e.value) ? e.value[0] : e.value;
                props.store.playback.setVolumeLive(v / 100);
              }}
              onChangeEnd={(e) => {
                const v = Array.isArray(e.value) ? e.value[0] : e.value;
                props.store.playback.setVolume(v / 100);
              }}
            />

            <View
              accessible
              accessibilityLabel="切换歌词栏"
              onPress={() => props.store.ui.toggleLyricsDrawer()}
              hoverStyle={{
                backgroundColor: props.store.ui.showLyricsDrawer()
                  ? p().surfaceSelected
                  : p().surfaceHover,
                borderColor: p().primary,
                scale: 1.06,
              }}
              activeStyle={{ scale: 0.92, opacity: 0.8 }}
              style={{
                width: 30,
                height: 30,
                borderRadius: RADIUS_DEFAULT,
                alignItems: "center",
                justifyContent: "center",
                backgroundColor: props.store.ui.showLyricsDrawer()
                  ? p().surfaceSelected
                  : "transparent",
                borderWidth: 1,
                borderColor: props.store.ui.showLyricsDrawer() ? p().primary : p().outline,
                ...stateTransition(140),
              }}
            >
              <VectorIcon
                name="Lyrics"
                size={16}
                color={() =>
                  props.store.ui.showLyricsDrawer() ? p().primary : p().onSurfaceVariant
                }
              />
            </View>
          </View>
        </View>
      </View>
    </View>
  );
}
