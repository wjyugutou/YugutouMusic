import { Scroll, Text, View } from "nsh";
import { Input } from "nsh/base";
import type { FavFolderDto } from "yugutou-music-native";
import type { AppStore } from "../store";
import { formatBytes } from "../theme/format";
import { VectorIcon } from "../theme/icons";
import { palette, RADIUS_DEFAULT, stateTransition } from "../theme/tokens";
import { ChamferButton, EmptyStateCard, TacticalBadge } from "./primitives";

export interface FoldersPanelProps {
  store: AppStore;
  compact?: boolean;
  onSelectDone?: () => void;
}

/** Favorite folders list + public Bilibili folder ID/URL import bar. */
export function FoldersPanel(props: FoldersPanelProps) {
  const p = () => palette();
  const folders = () => props.store.folders();
  const selectedId = () => props.store.selectedFolderId();

  const onSelectFolder = (folder: FavFolderDto) => {
    props.store.library.selectFolder(folder.id);
    props.onSelectDone?.();
  };

  return (
    <View
      style={{
        flex: 1,
        backgroundColor: p().surfacePanel,
        padding: props.compact ? 10 : 12,
        gap: 10,
      }}
    >
      {/* Header */}
      <View
        style={{
          flexDirection: "row",
          alignItems: "center",
          justifyContent: "space-between",
          gap: 8,
        }}
      >
        <View style={{ flexDirection: "row", alignItems: "center", gap: 6 }}>
          <VectorIcon name="LibraryMusic" size={16} color={() => p().primary} />
          <View>
            <Text style={{ fontSize: 10.5, fontWeight: "700", color: p().onSurfaceVariant }}>
              FAVORITES // 收藏夹列表
            </Text>
          </View>
        </View>
        {props.store.session() ? (
          <ChamferButton
            icon="Sync"
            size="sm"
            variant="ghost"
            accessibilityLabel="同步账号收藏夹"
            onPress={() => props.store.auth.refreshAccountAndFolders()}
          />
        ) : null}
      </View>

      {/* Public folder ID / URL import input */}
      <View style={{ flexDirection: "row", alignItems: "center", gap: 6 }}>
        <Input
          value={props.store.ui.folderInput()}
          placeholder="公开收藏夹 ID / 链接"
          onChange={(e) => props.store.ui.setFolderInput(e.value)}
          onSubmit={() => props.store.library.importFolderFromInput()}
          style={{
            flex: 1,
            height: 34,
            paddingHorizontal: 10,
            borderRadius: RADIUS_DEFAULT,
            borderWidth: 1,
            borderColor: p().outline,
            backgroundColor: p().surface,
            color: p().onSurface,
            placeholderColor: p().onSurfaceVariant,
            fontSize: 12.5,
          }}
        />
        <ChamferButton
          icon="Add"
          iconSize={18}
          size="sm"
          width={34}
          height={34}
          variant="primary"
          accessibilityLabel="导入收藏夹"
          onPress={() => props.store.library.importFolderFromInput()}
        />
      </View>

      {/* Folder items */}
      {folders().length === 0 ? (
        <EmptyStateCard
          icon="LibraryMusic"
          title="暂无收藏夹"
          subtitle="登录 B站同步收藏夹，或粘贴公开收藏夹 ID"
        />
      ) : (
        <Scroll style={{ flex: 1 }} contentStyle={{ gap: 6 }}>
          {folders().map((folder) => {
            const active = () => selectedId() === folder.id;
            return (
              <View
                hoverStyle={{
                  backgroundColor: active() ? p().surfaceSelected : p().surfaceHover,
                  borderColor: active() ? p().primary : p().outlineBright,
                }}
                activeStyle={{ scale: 0.985, opacity: 0.88 }}
                style={{
                  flexDirection: "row",
                  alignItems: "center",
                  justifyContent: "space-between",
                  paddingHorizontal: 10,
                  paddingVertical: 9,
                  borderRadius: RADIUS_DEFAULT,
                  backgroundColor: active() ? p().surfaceSelected : p().surfaceCard,
                  borderWidth: 1,
                  borderColor: active() ? p().primary : p().outline,
                  borderLeftWidth: active() ? 3 : 1,
                  gap: 8,
                  ...stateTransition(140),
                }}
              >
                <View
                  onPress={() => onSelectFolder(folder)}
                  style={{ flex: 1, gap: 2 }}
                >
                  <Text
                    style={{
                      fontSize: 13.5,
                      fontWeight: active() ? "700" : "500",
                      color: active() ? p().primary : p().onSurface,
                      numberOfLines: 1,
                    }}
                  >
                    {folder.title}
                  </Text>
                  <View style={{ flexDirection: "row", alignItems: "center", gap: 6 }}>
                    <Text style={{ fontSize: 11.5, color: p().onSurfaceVariant }}>
                      {`${folder.mediaCount} 首`}
                    </Text>
                    {folder.source === "Imported" ? (
                      <TacticalBadge label="导入" tone="neutral" />
                    ) : null}
                  </View>
                </View>

                <View
                  onPress={() => props.store.library.removeFolder(folder.id)}
                  accessibilityLabel={`移除收藏夹 ${folder.title}`}
                  hoverStyle={{ backgroundColor: p().surfaceCard, scale: 1.12 }}
                  activeStyle={{ scale: 0.9, opacity: 0.75 }}
                  style={{ padding: 4, borderRadius: RADIUS_DEFAULT, ...stateTransition(120) }}
                >
                  <VectorIcon name="Close" size={14} color={() => p().onSurfaceVariant} />
                </View>
              </View>
            );
          })}
        </Scroll>
      )}

      {/* Bottom CACHE // 缓存池 status card (Desktop sidebar) */}
      {!props.compact ? (
        <View
          style={{
            padding: 10,
            borderRadius: RADIUS_DEFAULT,
            backgroundColor: p().surfaceCard,
            borderWidth: 1,
            borderColor: p().outline,
            gap: 4,
          }}
        >
          <View style={{ flexDirection: "row", alignItems: "center", justifyContent: "space-between" }}>
            <Text style={{ fontSize: 10.5, fontWeight: "700", color: p().onSurfaceVariant }}>
              CACHE // 缓存池
            </Text>
            <Text style={{ fontSize: 12, fontWeight: "700", color: p().primary }}>
              {formatBytes(props.store.cacheStats().totalBytes)}
            </Text>
          </View>
          <Text style={{ fontSize: 11, color: p().onSurfaceVariant }}>
            {`已同步 ${props.store.cacheStats().fileCount} 首离线音频`}
          </Text>
        </View>
      ) : null}
    </View>
  );
}
