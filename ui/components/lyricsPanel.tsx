import { Scroll, Text, View } from "nsh";
import type { AppStore } from "../store";
import { VectorIcon } from "../theme/icons";
import { palette, RADIUS_DEFAULT, stateTransition } from "../theme/tokens";
import { ChamferButton, EmptyStateCard } from "./primitives";

export interface LyricsPanelProps {
  store: AppStore;
  variant: "desktop" | "car" | "mobile";
  onCloseCarLyrics?: () => void;
}

/**
 * Multi-platform lyrics panel:
 * - Desktop: 360px tactical side column
 * - Car: large-type driving lyrics (`LYRICS // 大字驾驶歌词` + `返回曲目列表`)
 * - Mobile: full-screen interactive lyrics inside player sheet
 */
export function LyricsPanel(props: LyricsPanelProps) {
  const p = () => palette();
  const isCar = props.variant === "car";
  const lyrics = () => props.store.lyrics();
  const activeIdx = () => props.store.activeLyricIndex();
  const state = () => props.store.lyricsState();

  return (
    <View
      style={{
        flex: 1,
        backgroundColor: p().surfacePanel,
        padding: isCar ? 18 : 14,
        gap: 12,
      }}
    >
      {/* Header */}
      <View
        style={{
          flexDirection: "row",
          alignItems: "center",
          justifyContent: "space-between",
          gap: 8,
          paddingBottom: isCar ? 12 : 10,
          borderBottomWidth: 1,
          borderBottomColor: p().outline,
          flexShrink: 0,
        }}
      >
        <View style={{ flexDirection: "row", alignItems: "center", gap: 8, flexShrink: 1 }}>
          {isCar ? <VectorIcon name="Lyrics" size={20} color={() => p().primary} /> : null}
          <Text
            style={{
              fontSize: isCar ? 17 : 11.5,
              fontWeight: "700",
              letterSpacing: isCar ? 0 : 0.6,
              color: isCar ? p().onSurface : p().onSurfaceVariant,
              numberOfLines: 1,
            }}
          >
            {isCar ? "LYRICS // 大字驾驶歌词" : "LYRICS // 实时同步歌词"}
          </Text>
        </View>

        <View style={{ flexDirection: "row", alignItems: "center", gap: 6, flexShrink: 0 }}>
          {props.store.currentTrack() ? (
            <ChamferButton
              icon="Refresh"
              size={isCar ? "md" : "sm"}
              variant="ghost"
              accessibilityLabel="重新获取歌词"
              onPress={() => props.store.lyricsCtrl.refreshLyrics()}
            />
          ) : null}
          {isCar && props.onCloseCarLyrics ? (
            <ChamferButton
              label="返回曲目列表"
              icon="FormatListBulleted"
              size="md"
              variant="secondary"
              onPress={props.onCloseCarLyrics}
            />
          ) : null}
        </View>
      </View>

      {/* Body */}
      {(() => {
        const st = state();
        const doc = lyrics();
        if (st.kind === "loading") {
          return (
            <EmptyStateCard
              icon="Lyrics"
              title="正在检索歌词..."
              subtitle="优先匹配 B站字幕与 LRCLIB 同步歌词"
            />
          );
        }
        if (st.kind === "error") {
          return (
            <EmptyStateCard
              icon="ErrorOutline"
              title="歌词加载失败"
              subtitle={st.message}
            />
          );
        }
        if (st.kind === "notFound" || !doc || doc.lines.length === 0) {
          return (
            <EmptyStateCard
              icon="Lyrics"
              title={props.store.currentTrack() ? "暂无匹配歌词" : "等待播放"}
              subtitle={
                props.store.currentTrack()
                  ? "可点击右上角刷新按钮重试远端检索"
                  : "播放任意曲目后将自动加载同步歌词"
              }
            />
          );
        }

        return (
          <Scroll
            style={{ flex: 1 }}
            contentStyle={{ gap: isCar ? 14 : 10, paddingVertical: 12 }}
          >
            {doc.lines.map((line, idx) => {
              const isActive = () => activeIdx() === idx;
              return (
                <View
                  onPress={doc.synced ? () => props.store.lyricsCtrl.seekToLyric(idx) : undefined}
                  hoverStyle={
                    doc.synced
                      ? {
                          backgroundColor: isActive() ? p().surfaceSelected : p().surfaceHover,
                        }
                      : undefined
                  }
                  activeStyle={doc.synced ? { scale: 0.985, opacity: 0.85 } : undefined}
                  style={{
                    paddingHorizontal: isCar ? 14 : 10,
                    paddingVertical: isCar ? 10 : 6,
                    borderRadius: RADIUS_DEFAULT,
                    backgroundColor: isActive() ? p().surfaceSelected : "transparent",
                    borderLeftWidth: isActive() ? 3 : 0,
                    borderLeftColor: p().primary,
                    ...stateTransition(180),
                  }}
                >
                  <Text
                    style={{
                      fontSize: isCar
                        ? isActive()
                          ? 26
                          : 19
                        : isActive()
                          ? 16
                          : 13.5,
                      fontWeight: isActive() ? "700" : "400",
                      color: isActive()
                        ? p().primary
                        : isCar
                          ? p().onSurfaceHud
                          : p().onSurfaceVariant,
                    }}
                  >
                    {line.text}
                  </Text>
                </View>
              );
            })}
          </Scroll>
        );
      })()}
    </View>
  );
}
