import { Scroll, Text, View } from "nsh";
import type { AppStore } from "../store";
import { LyricsPanel } from "../components/lyricsPanel";
import { ChamferButton, HudCoverFrame } from "../components/primitives";
import { TracksPanel } from "../components/tracks";
import { formatDuration, playModeLabel, trackDisplayTitle } from "../theme/format";
import { VectorIcon } from "../theme/icons";
import { CAR_BOTTOM_SAFE_AREA, surfaceSafeArea } from "../theme/layout";
import {
  hudTransition,
  palette,
  RADIUS_DEFAULT,
  RADIUS_MD,
  stateTransition,
} from "../theme/tokens";

export interface CarLayoutProps {
  store: AppStore;
}

/**
 * BYD Seal 06 EV (12.8" DiLink 100) dual-theme driving HUD:
 * - Zero text fields (strict driving safety guardrail)
 * - Zero loop animations
 * - >= 60px oversized touch controls
 * - >= 32px explicit bottom safe area padding
 */
export function CarLayout(props: CarLayoutProps) {
  const p = () => palette();
  const track = () => props.store.currentTrack();
  const duration = () => Math.max(1, props.store.durationSecs());
  const pos = () => props.store.positionSecs();
  const progressPct = () => Math.min(100, Math.max(0, (pos() / duration()) * 100));
  const isShuffle = () => props.store.playMode() === "Shuffle";
  const isRepeatActive = () =>
    props.store.playMode() === "LoopAll" || props.store.playMode() === "LoopOne";
  const insets = () => surfaceSafeArea();

  const lyricPreview = () => {
    const doc = props.store.lyrics();
    const idx = props.store.activeLyricIndex();
    if (doc && doc.lines.length > 0) {
      const cur = idx !== null && idx >= 0 ? idx : 0;
      return {
        prev: cur > 0 ? doc.lines[cur - 1]!.text : "",
        curr: doc.lines[cur]?.text ?? "",
        next: cur + 1 < doc.lines.length ? doc.lines[cur + 1]!.text : "",
      };
    }
    return {
      prev: "",
      curr: track() ? "点击查看大字驾驶歌词" : "选择右侧曲目开始驾驶播放",
      next: "",
    };
  };

  // Static HUD spectrum bar heights (zero loop animations for driving safety)
  const SPECTRUM_HEIGHTS = [6, 12, 16, 10, 18, 13, 17, 8, 15, 18, 11, 7, 15, 13, 9, 6, 8, 11, 6, 9];

  return (
    <View
      style={{
        flex: 1,
        flexDirection: "row",
        backgroundColor: p().surface,
        paddingLeft: insets().left,
        paddingRight: insets().right,
        paddingBottom: CAR_BOTTOM_SAFE_AREA + insets().bottom,
      }}
    >
      {/* Left 38%: Centered Driving Now-Playing HUD Deck */}
      <View
        style={{
          width: "38%",
          paddingHorizontal: 20,
          paddingVertical: 18,
          gap: 14,
          backgroundColor: p().surfacePanel,
          borderRightWidth: 1,
          borderRightColor: p().outline,
          justifyContent: "space-between",
        }}
      >
        {/* Top: Centered Large Cover + Title/Artist for 60-80cm driving sightline */}
        <View style={{ alignItems: "center", gap: 12 }}>
          <View
            style={{
              scale: props.store.isPlaying() ? 1 : 0.94,
              ...hudTransition(260),
            }}
          >
            <HudCoverFrame src={track()?.cover} size={172} showCrosshairs />
          </View>
          <View style={{ alignItems: "center", gap: 4, width: "100%" }}>
            <Text
              style={{
                fontSize: 21,
                fontWeight: "700",
                color: p().onSurface,
                textAlign: "center",
                numberOfLines: 1,
              }}
            >
              {track() ? trackDisplayTitle(track()!, props.store.cleanTitles()) : "等待选择歌曲"}
            </Text>
            <Text
              style={{
                fontSize: 13.5,
                color: p().onSurfaceVariant,
                textAlign: "center",
                numberOfLines: 1,
              }}
            >
              {track()?.artist ?? "正在驾驶播放 · DiLink 100"}
            </Text>
          </View>
        </View>

        {/* Middle: 3-line synced lyrics preview card -> toggles right large-type car lyrics */}
        <View
          accessible
          accessibilityLabel="切换右侧大字歌词视图"
          onPress={() => props.store.ui.toggleDrivingLyrics()}
          hoverStyle={{
            backgroundColor: p().surfaceSelected,
            borderColor: p().primary,
          }}
          activeStyle={{ scale: 0.98, opacity: 0.85 }}
          style={{
            minHeight: 88,
            paddingHorizontal: 14,
            paddingVertical: 10,
            borderRadius: RADIUS_MD,
            backgroundColor: props.store.ui.showDrivingLyrics()
              ? p().surfaceSelected
              : p().surface,
            borderWidth: 1,
            borderColor: props.store.ui.showDrivingLyrics() ? p().primary : p().outline,
            alignItems: "center",
            justifyContent: "center",
            gap: 4,
            ...stateTransition(160),
          }}
        >
          <View style={{ position: "absolute", top: 8, right: 10 }}>
            <VectorIcon
              name="Lyrics"
              size={14}
              color={() =>
                props.store.ui.showDrivingLyrics() ? p().primary : p().onSurfaceVariant
              }
            />
          </View>
          {lyricPreview().prev ? (
            <Text
              style={{
                fontSize: 12,
                color: p().onSurfaceVariant,
                textAlign: "center",
                numberOfLines: 1,
              }}
            >
              {lyricPreview().prev}
            </Text>
          ) : null}
          <Text
            style={{
              fontSize: 16,
              fontWeight: "700",
              color: p().primary,
              textAlign: "center",
              numberOfLines: 1,
            }}
          >
            {lyricPreview().curr}
          </Text>
          {lyricPreview().next ? (
            <Text
              style={{
                fontSize: 12,
                color: p().onSurfaceVariant,
                textAlign: "center",
                numberOfLines: 1,
              }}
            >
              {lyricPreview().next}
            </Text>
          ) : null}
        </View>

        {/* Static HUD // SPECTRUM */}
        <View
          style={{
            flexDirection: "row",
            alignItems: "center",
            gap: 8,
            paddingHorizontal: 10,
            paddingVertical: 7,
            borderRadius: RADIUS_DEFAULT,
            backgroundColor: p().surface,
            borderWidth: 1,
            borderColor: p().outline,
          }}
        >
          <Text style={{ fontSize: 10, fontWeight: "700", color: p().primary }}>
            HUD // SPECTRUM
          </Text>
          <View
            style={{
              flex: 1,
              flexDirection: "row",
              alignItems: "flex-end",
              justifyContent: "space-between",
              height: 18,
            }}
          >
            {SPECTRUM_HEIGHTS.map((h, i) => (
              <View
                style={{
                  width: 3,
                  height: h,
                  backgroundColor: i < 14 ? p().primary : p().outlineBright,
                }}
              />
            ))}
          </View>
          <Text style={{ fontSize: 10.5, color: p().onSurfaceVariant }}>-4.2 dB</Text>
        </View>

        {/* Bottom Control Deck: Repeat/Shuffle + Progress bar + Oversized Transport */}
        <View style={{ gap: 12 }}>
          {/* Centered secondary mode buttons */}
          <View style={{ flexDirection: "row", alignItems: "center", justifyContent: "center", gap: 14 }}>
            <View
              accessible
              accessibilityLabel={`循环模式：${playModeLabel(props.store.playMode())}`}
              onPress={() => props.store.cycleRepeatMode()}
              hoverStyle={{ backgroundColor: p().surfaceHover, borderColor: p().primary, scale: 1.06 }}
              activeStyle={{ scale: 0.93, opacity: 0.82 }}
              style={{
                width: 40,
                height: 36,
                borderRadius: RADIUS_DEFAULT,
                alignItems: "center",
                justifyContent: "center",
                backgroundColor: isRepeatActive() ? p().surfaceSelected : p().surfaceCard,
                borderWidth: 1,
                borderColor: isRepeatActive() ? p().primary : p().outline,
                ...stateTransition(120),
              }}
            >
              <VectorIcon
                name={() => (props.store.playMode() === "LoopOne" ? "RepeatOne" : "Repeat")}
                size={18}
                color={() => (isRepeatActive() ? p().primary : p().onSurfaceVariant)}
              />
            </View>
            <View
              accessible
              accessibilityLabel="随机播放"
              onPress={() => props.store.toggleShuffle()}
              hoverStyle={{ backgroundColor: p().surfaceHover, borderColor: p().primary, scale: 1.06 }}
              activeStyle={{ scale: 0.93, opacity: 0.82 }}
              style={{
                width: 40,
                height: 36,
                borderRadius: RADIUS_DEFAULT,
                alignItems: "center",
                justifyContent: "center",
                backgroundColor: isShuffle() ? p().surfaceSelected : p().surfaceCard,
                borderWidth: 1,
                borderColor: isShuffle() ? p().primary : p().outline,
                ...stateTransition(120),
              }}
            >
              <VectorIcon
                name="Shuffle"
                size={18}
                color={() => (isShuffle() ? p().primary : p().onSurfaceVariant)}
              />
            </View>
          </View>

          {/* Progress bar + timestamps underneath */}
          <View style={{ gap: 5 }}>
            <View
              style={{
                width: "100%",
                height: 12,
                justifyContent: "center",
                position: "relative",
              }}
            >
              <View
                style={{
                  width: "100%",
                  height: 4,
                  borderRadius: 0,
                  backgroundColor: p().surfaceCard,
                  overflow: "hidden",
                }}
              >
                <View
                  style={{
                    width: `${progressPct()}%`,
                    height: 4,
                    borderRadius: 0,
                    backgroundColor: p().primary,
                  }}
                />
              </View>
              <View
                style={{
                  position: "absolute",
                  left: `${progressPct()}%`,
                  width: 4,
                  height: 12,
                  borderRadius: 0,
                  backgroundColor: p().primary,
                  boxShadow: p().primaryGlow,
                }}
              />
            </View>
            <View style={{ flexDirection: "row", alignItems: "center", justifyContent: "space-between" }}>
              <Text style={{ fontSize: 12, fontWeight: "600", color: p().primary }}>
                {formatDuration(pos())}
              </Text>
              <Text style={{ fontSize: 12, color: p().onSurfaceVariant }}>
                {formatDuration(props.store.durationSecs())}
              </Text>
            </View>
          </View>

          {/* Oversized >= 60px centered driving transport controls */}
          <View style={{ flexDirection: "row", alignItems: "center", justifyContent: "center", gap: 24 }}>
            <View
              accessible
              accessibilityLabel="上一首"
              onPress={() => props.store.playback.prevTrack()}
              hoverStyle={{ backgroundColor: p().surfaceHover, scale: 1.06 }}
              activeStyle={{ scale: 0.93, opacity: 0.8 }}
              style={{
                minWidth: 64,
                minHeight: 60,
                alignItems: "center",
                justifyContent: "center",
                borderRadius: RADIUS_MD,
                ...stateTransition(120),
              }}
            >
              <VectorIcon name="SkipPrevious" size={28} color={() => p().onSurface} />
            </View>

            <ChamferButton
              icon={() => (props.store.isPlaying() ? "Pause" : "PlayArrow")}
              iconSize={32}
              width={82}
              height={60}
              size="lg"
              variant="primary"
              accessibilityLabel={props.store.isPlaying() ? "暂停" : "播放"}
              onPress={() => props.store.playback.togglePlayPause()}
            />

            <View
              accessible
              accessibilityLabel="下一首"
              onPress={() => props.store.playback.nextTrack(false)}
              hoverStyle={{ backgroundColor: p().surfaceHover, scale: 1.06 }}
              activeStyle={{ scale: 0.93, opacity: 0.8 }}
              style={{
                minWidth: 64,
                minHeight: 60,
                alignItems: "center",
                justifyContent: "center",
                borderRadius: RADIUS_MD,
                ...stateTransition(120),
              }}
            >
              <VectorIcon name="SkipNext" size={28} color={() => p().onSurface} />
            </View>
          </View>
        </View>
      </View>

      {/* Right 62%: Folder capsules + Track list OR Large-type Driving Lyrics */}
      <View style={{ flex: 1 }}>
        {props.store.ui.showDrivingLyrics() ? (
          <LyricsPanel
            store={props.store}
            variant="car"
            onCloseCarLyrics={() => props.store.ui.closeDrivingLyrics()}
          />
        ) : (
          <View style={{ flex: 1 }}>
            {props.store.folders().length > 0 ? (
              <View
                style={{
                  paddingHorizontal: 14,
                  paddingTop: 14,
                  paddingBottom: 6,
                  backgroundColor: p().surface,
                }}
              >
                <Scroll horizontal contentStyle={{ gap: 8 }}>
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
                          minHeight: 40,
                          paddingHorizontal: 16,
                          borderRadius: RADIUS_DEFAULT,
                          alignItems: "center",
                          justifyContent: "center",
                          backgroundColor: active() ? p().primary : p().surfaceCard,
                          borderWidth: 1,
                          borderColor: active() ? p().primary : p().outline,
                          ...stateTransition(140),
                        }}
                      >
                        <Text
                          style={{
                            fontSize: 13.5,
                            fontWeight: active() ? "700" : "500",
                            color: active() ? p().onPrimary : p().onSurfaceHud,
                          }}
                        >
                          {`${folder.title} (${folder.mediaCount})`}
                        </Text>
                      </View>
                    );
                  })}
                </Scroll>
              </View>
            ) : null}
            <TracksPanel store={props.store} layout={() => "Car"} hideSearch hideToolbar />
          </View>
        )}
      </View>
    </View>
  );
}
