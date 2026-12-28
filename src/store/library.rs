use std::collections::HashSet;
use std::rc::Rc;
use std::time::Duration;

use yugutou_music_core::{FavFolder, FolderSource, MAX_FOLDER_PAGES, Track, parse_fav_media_id};
use nsh_core::prelude::*;

use super::{AppStore, MobileTab, PlaybackPhase, format_apm_error};

impl AppStore {
    pub(super) fn sync_has_tracks(&self) {
        let next = !self.queue.borrow().is_empty()
            || self.tracks.with_untracked(|list| !list.is_empty());
        if self.has_tracks.get_untracked() != next {
            self.has_tracks.set(next);
        }
    }

    pub fn selected_folder(&self) -> Option<FavFolder> {
        let id = self.selected_folder_id.get()?;
        self.folders
            .with(|list| list.iter().find(|f| f.id == id).cloned())
    }

    pub fn has_filtered_tracks(&self) -> bool {
        let query = self.ui.search_query.get();
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return self.tracks.with(|list| !list.is_empty());
        }
        self.tracks.with(|list| {
            list.iter().any(|t| {
                t.title.to_lowercase().contains(&q)
                    || t.raw_title.to_lowercase().contains(&q)
                    || t.artist.to_lowercase().contains(&q)
                    || t.bvid.to_lowercase().contains(&q)
            })
        })
    }

    pub fn filtered_tracks(&self) -> Vec<Track> {
        let query = self.ui.search_query.get();
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return self.tracks.get();
        }
        self.tracks.with(|all| {
            all.iter()
                .filter(|t| {
                    t.title.to_lowercase().contains(&q)
                        || t.raw_title.to_lowercase().contains(&q)
                        || t.artist.to_lowercase().contains(&q)
                        || t.bvid.to_lowercase().contains(&q)
                })
                .cloned()
                .collect()
        })
    }

    /// Removes a favorite folder from the local folder list and persists the change.
    pub fn remove_folder(&self, media_id: u64) {
        let removed_title = self
            .folders
            .get_untracked()
            .into_iter()
            .find(|f| f.id == media_id)
            .map(|f| f.title);
        let Some(title) = removed_title else {
            return;
        };

        self.folders
            .update(|list| list.retain(|f| f.id != media_id));

        if self.selected_folder_id.get_untracked() == Some(media_id) {
            if let Some(prev) = self.folder_load_task.borrow_mut().take() {
                prev.cancel();
            }
            self.folder_load_generation
                .set(self.folder_load_generation.get().wrapping_add(1));
            self.loading_folder.set(false);
            self.selected_folder_id.set(None);
            self.tracks.set(Vec::new());
            if self.playback_phase.get_untracked() == PlaybackPhase::Idle
                && self.queue_folder_id.get() == Some(media_id)
            {
                self.queue.borrow_mut().replace_tracks(Vec::new(), None);
                self.queue_folder_id.set(None);
            }
            self.sync_has_tracks();
        }

        self.status_message
            .set(format!("已从列表移除收藏夹「{title}」"));
        self.persist();
    }

    fn upsert_folder(&self, folder: FavFolder) {
        self.folders.update(|list| {
            if let Some(existing) = list.iter_mut().find(|f| f.id == folder.id) {
                *existing = folder;
            } else {
                list.push(folder);
            }
        });
    }

    /// Imports any public (or authorized private) Bilibili favorite folder by ID or URL.
    pub fn import_folder_from_input(&self) {
        let raw = self.ui.folder_input.get_untracked();
        let media_id = match parse_fav_media_id(&raw) {
            Ok(id) => id,
            Err(err) => {
                self.status_message.set(err.to_string());
                return;
            }
        };
        self.ui.clear_folder_input();
        self.load_folder_tracks(media_id, true);
    }

    pub fn select_folder(&self, media_id: u64) {
        self.selected_folder_id.set(Some(media_id));
        self.ui.set_mobile_tab(MobileTab::Tracks);
        self.persist();
        self.load_folder_tracks(media_id, false);
    }

    pub(super) fn load_folder_tracks(&self, media_id: u64, mark_imported: bool) {
        if let Some(prev) = self.folder_load_task.borrow_mut().take() {
            prev.cancel();
        }
        let load_gen = self.folder_load_generation.get().wrapping_add(1);
        self.folder_load_generation.set(load_gen);

        let store = self.clone();
        self.loading_folder.set(true);
        self.status_message
            .set(format!("正在拉取收藏夹 {media_id} 的歌曲..."));

        let task = self.spawn_store(async move {
            let mut folder_title = format!("收藏夹 {media_id}");
            let mut total_hint: u32 = 0;
            let mut loaded_count: usize = 0;
            let mut skipped_total: usize = 0;
            let mut seen_ids = HashSet::new();

            for pn in 1..=MAX_FOLDER_PAGES {
                if pn > 5 {
                    let _ = background(async {
                        tokio::time::sleep(Duration::from_millis(120)).await;
                    })
                    .await;
                    if store.folder_load_generation.get() != load_gen {
                        return;
                    }
                }

                let client = store.client.clone();
                let res =
                    background(async move { client.fetch_folder_tracks_page(media_id, pn).await })
                        .await;

                if store.folder_load_generation.get() != load_gen {
                    return;
                }
                if !mark_imported && store.selected_folder_id.get_untracked() != Some(media_id) {
                    store.loading_folder.set(false);
                    return;
                }

                match res {
                    Ok(Ok(page)) => {
                        skipped_total += page.skipped_count;
                        let new_tracks: Vec<Track> = page
                            .tracks
                            .into_iter()
                            .filter(|t| seen_ids.insert(t.id.clone()))
                            .collect();
                        loaded_count += new_tracks.len();

                        if pn == 1 {
                            let mut folder = page.folder.unwrap_or(FavFolder {
                                id: media_id,
                                title: folder_title.clone(),
                                media_count: loaded_count as u32,
                                cover: String::new(),
                                mid: 0,
                                source: FolderSource::Imported,
                            });
                            if !mark_imported
                                && let Some(existing) = store
                                    .folders
                                    .get_untracked()
                                    .into_iter()
                                    .find(|f| f.id == folder.id)
                            {
                                folder.source = existing.source;
                            }
                            folder_title = folder.title.clone();
                            total_hint = folder.media_count;

                            store.upsert_folder(folder);
                            store.selected_folder_id.set(Some(media_id));
                            store.tracks.set(new_tracks.clone());

                            // Only seed the playback queue when it is currently empty and nothing
                            // is playing, so browsing another folder never disrupts active playback.
                            let should_init_queue = store.queue.borrow().is_empty()
                                && store.playback_phase.get_untracked() == PlaybackPhase::Idle
                                && store.current_track.with_untracked(|t| t.is_none());
                            if should_init_queue && !new_tracks.is_empty() {
                                let cur_id = store.current_track_id.get_untracked();
                                if let Some(matched) = cur_id
                                    .as_deref()
                                    .and_then(|id| new_tracks.iter().find(|t| t.id == id))
                                {
                                    store.current_track.set(Some(Rc::new(matched.clone())));
                                }
                                store
                                    .queue
                                    .borrow_mut()
                                    .replace_tracks(new_tracks, cur_id.as_deref());
                                store.queue_folder_id.set(Some(media_id));
                            }
                            store.sync_has_tracks();
                            store.ui.set_mobile_tab(MobileTab::Tracks);
                            store.persist();
                        } else if !new_tracks.is_empty() {
                            store
                                .tracks
                                .update(|list| list.extend(new_tracks.iter().cloned()));
                            if store.queue_folder_id.get() == Some(media_id) {
                                if store.current_track.with_untracked(|t| t.is_none())
                                    && let Some(cur_id) = store.current_track_id.get_untracked()
                                    && let Some(matched) =
                                        new_tracks.iter().find(|t| t.id == cur_id)
                                {
                                    store.current_track.set(Some(Rc::new(matched.clone())));
                                }
                                store.queue.borrow_mut().append_tracks(new_tracks);
                            }
                            store.sync_has_tracks();
                        }

                        let hit_cap = pn == MAX_FOLDER_PAGES && page.has_more && !page.empty_raw;
                        if !page.has_more || page.empty_raw || hit_cap {
                            store.loading_folder.set(false);
                            let mut status =
                                format!("已加载「{folder_title}」· 共 {loaded_count} 首");
                            if skipped_total > 0 {
                                status.push_str(&format!("（跳过 {skipped_total} 个失效视频）"));
                            } else if hit_cap {
                                status.push_str("（已达拉取上限）");
                            }
                            store.status_message.set(status);
                            break;
                        }

                        if total_hint > 0 {
                            store.status_message.set(format!(
                                "正在同步「{folder_title}」· {loaded_count}/{total_hint} 首..."
                            ));
                        } else {
                            store.status_message.set(format!(
                                "正在同步「{folder_title}」· 已加载 {loaded_count} 首..."
                            ));
                        }
                    }
                    Ok(Err(err)) => {
                        store.loading_folder.set(false);
                        if pn == 1 {
                            store
                                .status_message
                                .set(format_apm_error("加载收藏夹失败", &err));
                        } else {
                            let detail = format_apm_error(&format!("第 {pn} 页失败"), &err);
                            store.status_message.set(format!(
                                "已加载「{folder_title}」· {loaded_count} 首（{detail}）"
                            ));
                        }
                        break;
                    }
                    Err(err) => {
                        store.loading_folder.set(false);
                        if pn == 1 {
                            store.status_message.set(format!("拉取任务异常：{err}"));
                        } else {
                            store.status_message.set(format!(
                                "已加载「{folder_title}」· {loaded_count} 首（第 {pn} 页异常：{err}）"
                            ));
                        }
                        break;
                    }
                }
            }
        });

        *self.folder_load_task.borrow_mut() = Some(task);
    }

    /// Expands a multi-part Bilibili video (e.g., singing stream cut / album) into all parts.
    pub fn expand_track_pages(&self, bvid: String, folder_id: u64) {
        let load_gen = self.folder_load_generation.get();
        let store = self.clone();
        self.status_message
            .set(format!("正在展开多 P 合集 {bvid}..."));

        self.spawn_store(async move {
            let client = store.client.clone();
            let bvid_clone = bvid.clone();
            let res =
                background(async move { client.fetch_video_pages(&bvid_clone, folder_id).await })
                    .await;

            if store.folder_load_generation.get() != load_gen
                || store.selected_folder_id.get_untracked() != Some(folder_id)
            {
                return;
            }

            match res {
                Ok(Ok(pages)) if pages.len() > 1 => {
                    let part_count = pages.len();
                    store.tracks.update(|list| {
                        if let Some(pos) = list.iter().position(|t| t.bvid == bvid) {
                            list.retain(|t| t.bvid != bvid);
                            for (offset, p) in pages.iter().cloned().enumerate() {
                                list.insert(pos + offset, p);
                            }
                        }
                    });
                    if store.queue.borrow().tracks().iter().any(|t| t.bvid == bvid) {
                        store.queue.borrow_mut().replace_bvid_tracks(&bvid, pages);
                    }
                    store
                        .status_message
                        .set(format!("已展开 {bvid} 的 {part_count} 个分 P"));
                }
                Ok(Ok(_)) => {
                    store.status_message.set("该视频只有 1 个分 P".into());
                }
                Ok(Err(err)) => {
                    store
                        .status_message
                        .set(format_apm_error("展开分 P 失败", &err));
                }
                Err(err) => {
                    store.status_message.set(format!("任务异常：{err}"));
                }
            }
        });
    }
}
