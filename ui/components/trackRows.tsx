import { Text, View } from "nsh";
import type { TrackDto } from "yugutou-music-native";
import type { AppStore } from "../store";
import { formatDuration, trackDisplayTitle } from "../theme/format";
import { VectorIcon } from "../theme/icons";
import type { LayoutMetrics } from "../theme/layout";
import { palette, RADIUS_DEFAULT, stateTransition } from "../theme/tokens";
import { EqBarsIndicator, HudCoverFrame, TacticalBadge } from "./primitives";

export const DESKTOP_INDEX_W = 28;
export const DESKTOP_SOURCE_W = 196;

export interface TrackRowProps {
  store: AppStore;
  item: () => TrackDto;
  index: () => number;
  isCurrent: () => boolean;
  isCached: () => boolean;
  metrics: () => LayoutMetrics;
  onTrackPressed?: (track: TrackDto) => void;
}

/** Car cockpit track row: no cover thumb, large legible typography for driving glanceability. */
export function CarTrackRow(props: TrackRowProps) {
  const p = () => palette();
  return (
    <View
      hoverStyle={{
        backgroundColor: props.isCurrent() ? p().surfaceSelected : p().surfaceHover,
        borderColor: props.isCurrent() ? p().primary : p().outlineBright,
      }}
      activeStyle={{ scale: 0.99, opacity: 0.88 }}
      style={{
        minHeight: 72,
        paddingHorizontal: 16,
        paddingVertical: 12,
        borderRadius: RADIUS_DEFAULT,
        flexDirection: "row",
        alignItems: "center",
        gap: 14,
        backgroundColor: props.isCurrent() ? p().surfaceSelected : p().surfacePanel,
        borderWidth: 1,
        borderColor: props.isCurrent() ? p().outlineBright : p().outline,
        borderLeftWidth: props.isCurrent() ? 3 : 1,
        borderLeftColor: props.isCurrent() ? p().primary : p().outline,
        ...stateTransition(140),
      }}
    >
      <View
        onPress={() => {
          const t = props.item();
          props.store.playback.playTrackById(t.id);
          props.onTrackPressed?.(t);
        }}
        style={{
          flex: 1,
          flexDirection: "row",
          alignItems: "center",
          gap: 14,
          minWidth: 0,
        }}
      >
        <View style={{ width: 28, alignItems: "center", justifyContent: "center" }}>
          {props.isCurrent() ? (
            <VectorIcon name="GraphicEq" size={20} color={() => p().primary} />
          ) : (
            <Text style={{ fontSize: 13.5, fontWeight: "600", color: p().onSurfaceVariant }}>
              {String(props.index() + 1).padStart(2, "0")}
            </Text>
          )}
        </View>

        <View style={{ flex: 1, gap: 3, minWidth: 0 }}>
          <Text
            style={{
              fontSize: 17,
              fontWeight: props.isCurrent() ? "700" : "600",
              color: props.isCurrent() ? p().primary : p().onSurface,
              numberOfLines: 1,
            }}
          >
            {trackDisplayTitle(props.item(), props.store.cleanTitles())}
          </Text>
          <Text style={{ fontSize: 13.5, color: p().onSurfaceVariant, numberOfLines: 1 }}>
            {props.item().partTitle
              ? `${props.item().artist} · P${props.item().partIndex} ${props.item().partTitle}`
              : props.isCached()
                ? `${props.item().artist} · 已缓存`
                : props.item().artist}
          </Text>
        </View>
      </View>

      <View style={{ flexDirection: "row", alignItems: "center", gap: 8, flexShrink: 0 }}>
        {props.item().pageCount > 1 ? (
          <TacticalBadge
            label={`多P (${props.item().pageCount})`}
            tone="secondary"
            onPress={() => {
              const t = props.item();
              props.store.library.expandTrackPages(t.bvid, t.folderId);
            }}
          />
        ) : null}
        {props.isCached() ? <TacticalBadge label="已缓存" tone="primary" /> : null}
        <Text
          style={{
            width: 56,
            textAlign: "right",
            fontSize: 14,
            fontWeight: props.isCurrent() ? "700" : "500",
            color: props.isCurrent() ? p().primary : p().onSurfaceVariant,
          }}
        >
          {formatDuration(props.item().durationSecs)}
        </Text>
      </View>
    </View>
  );
}

/** Mobile track row: no index column, flat bottom divider, cache badge placed below title. */
export function MobileTrackRow(props: TrackRowProps) {
  const p = () => palette();
  return (
    <View
      hoverStyle={{
        backgroundColor: props.isCurrent() ? p().surfaceSelected : p().surfaceHover,
      }}
      activeStyle={{ scale: 0.99, opacity: 0.86 }}
      style={{
        minHeight: 62,
        paddingLeft: 11,
        paddingRight: 10,
        paddingVertical: 9,
        flexDirection: "row",
        alignItems: "center",
        gap: 12,
        backgroundColor: props.isCurrent() ? p().surfaceSelected : "transparent",
        borderBottomWidth: 1,
        borderBottomColor: p().outline,
        borderLeftWidth: 3,
        borderLeftColor: props.isCurrent() ? p().primary : "transparent",
        ...stateTransition(140),
      }}
    >
      <View
        onPress={() => {
          const t = props.item();
          props.store.playback.playTrackById(t.id);
          props.onTrackPressed?.(t);
        }}
        style={{
          flex: 1,
          flexDirection: "row",
          alignItems: "center",
          gap: 12,
          minWidth: 0,
        }}
      >
        <HudCoverFrame src={props.item().cover} size={44} />

        <View style={{ flex: 1, gap: 4, minWidth: 0 }}>
          <Text
            style={{
              fontSize: 14.5,
              fontWeight: props.isCurrent() ? "700" : "500",
              color: props.isCurrent() ? p().primary : p().onSurface,
              numberOfLines: 1,
            }}
          >
            {trackDisplayTitle(props.item(), props.store.cleanTitles())}
          </Text>

          <View style={{ flexDirection: "row", alignItems: "center", gap: 6, minWidth: 0 }}>
            {props.isCached() ? <TacticalBadge label="已缓存" tone="primary" /> : null}
            <Text
              style={{
                flexShrink: 1,
                fontSize: 12,
                color: p().onSurfaceVariant,
                numberOfLines: 1,
              }}
            >
              {props.item().partTitle
                ? `${props.item().artist} · P${props.item().partIndex} ${props.item().partTitle}`
                : props.item().artist}
            </Text>
          </View>
        </View>
      </View>

      {props.item().pageCount > 1 ? (
        <TacticalBadge
          label={`多P (${props.item().pageCount})`}
          tone="secondary"
          onPress={() => {
            const t = props.item();
            props.store.library.expandTrackPages(t.bvid, t.folderId);
          }}
        />
      ) : null}

      <View style={{ flexDirection: "row", alignItems: "center", gap: 4, flexShrink: 0 }}>
        <Text
          style={{
            width: 44,
            textAlign: "right",
            fontSize: 12,
            fontWeight: props.isCurrent() ? "700" : "500",
            color: props.isCurrent() ? p().primary : p().onSurfaceVariant,
          }}
        >
          {formatDuration(props.item().durationSecs)}
        </Text>
        <View
          onPress={() => {
            const t = props.item();
            if (t.pageCount > 1) {
              props.store.library.expandTrackPages(t.bvid, t.folderId);
            } else {
              props.store.playback.playTrackById(t.id);
            }
          }}
          style={{ padding: 2 }}
        >
          <VectorIcon name="MoreVert" size={16} color={() => p().onSurfaceVariant} />
        </View>
      </View>
    </View>
  );
}

/** Desktop table row: strict 4-column alignment, flat divider, left cyan accent bar. */
export function DesktopTrackRow(props: TrackRowProps) {
  const p = () => palette();
  return (
    <View
      hoverStyle={{
        backgroundColor: props.isCurrent() ? p().surfaceSelected : p().surfaceHover,
      }}
      activeStyle={{ scale: 0.995, opacity: 0.88 }}
      style={{
        minHeight: 52,
        paddingLeft: props.metrics().rowPx,
        paddingRight: props.metrics().rowPx,
        paddingVertical: 7,
        flexDirection: "row",
        alignItems: "center",
        gap: props.metrics().rowGap,
        backgroundColor: props.isCurrent() ? p().surfaceSelected : "transparent",
        borderBottomWidth: 1,
        borderBottomColor: p().outline,
        borderLeftWidth: 3,
        borderLeftColor: props.isCurrent() ? p().primary : "transparent",
        ...stateTransition(140),
      }}
    >
      <View
        onPress={() => {
          const t = props.item();
          props.store.playback.playTrackById(t.id);
          props.onTrackPressed?.(t);
        }}
        style={{
          flex: 1,
          flexDirection: "row",
          alignItems: "center",
          gap: props.metrics().rowGap,
          minWidth: 0,
        }}
      >
        <View style={{ width: DESKTOP_INDEX_W, alignItems: "center", justifyContent: "center" }}>
          {props.isCurrent() ? (
            <EqBarsIndicator active={() => props.store.isPlaying()} size={14} />
          ) : (
            <Text style={{ fontSize: 12, color: p().onSurfaceVariant }}>
              {String(props.index() + 1).padStart(2, "0")}
            </Text>
          )}
        </View>

        <HudCoverFrame src={props.item().cover} size={props.metrics().coverThumbSize} />

        <View style={{ flex: 1, gap: 2, minWidth: 0 }}>
          <Text
            style={{
              fontSize: props.metrics().titleSize,
              fontWeight: props.isCurrent() ? "700" : "500",
              color: props.isCurrent() ? p().primary : p().onSurface,
              numberOfLines: 1,
            }}
          >
            {trackDisplayTitle(props.item(), props.store.cleanTitles())}
          </Text>
          <Text
            style={{
              fontSize: props.metrics().subtitleSize,
              color: p().onSurfaceVariant,
              numberOfLines: 1,
            }}
          >
            {props.item().partTitle
              ? `${props.item().artist} · P${props.item().partIndex} ${props.item().partTitle}`
              : props.item().artist}
          </Text>
        </View>
      </View>

      <View
        style={{
          width: DESKTOP_SOURCE_W,
          flexDirection: "row",
          alignItems: "center",
          gap: 6,
          flexShrink: 0,
          overflow: "hidden",
        }}
      >
        {props.isCached() ? <TacticalBadge label="已缓存" tone="primary" /> : null}
        {props.item().pageCount > 1 ? (
          <TacticalBadge
            label={`多P (${props.item().pageCount})`}
            tone="secondary"
            onPress={() => {
              const t = props.item();
              props.store.library.expandTrackPages(t.bvid, t.folderId);
            }}
          />
        ) : null}
        {props.item().bvid ? (
          <Text
            style={{
              fontSize: 11,
              color: p().onSurfaceVariant,
              numberOfLines: 1,
              flexShrink: 1,
            }}
          >
            {props.item().bvid}
          </Text>
        ) : null}
      </View>

      <Text
        style={{
          width: props.metrics().durationW,
          textAlign: "right",
          fontSize: props.metrics().durationSize,
          fontWeight: props.isCurrent() ? "700" : "400",
          color: props.isCurrent() ? p().primary : p().onSurfaceVariant,
        }}
      >
        {formatDuration(props.item().durationSecs)}
      </Text>
    </View>
  );
}
