import { expect, open, test } from "nsh/test";

test("verifies 3-device layouts and account settings without demo playlist or cookie login", async () => {
  const app = await open(".");
  const initialTexts = app.texts().join("\n");
  expect(initialTexts).toContain("鱼骨头播放器");
  expect(initialTexts).not.toContain("示例歌单");
  expect(initialTexts).not.toContain("紧凑档位");

  // Cycle layout: Auto -> Car cockpit mode (BYD Seal 06 EV 12.8" DiLink 100)
  await app.press("视图:自动适配");
  const carTexts = app.texts().join("\n");
  expect(carTexts).toContain("海豹06EV 车机");
  expect(carTexts).toContain("正在驾驶播放");

  // Toggle right large-type car lyrics view via the left compact lyrics card
  await app.press("切换右侧大字歌词视图");
  const carLyricsTexts = app.texts().join("\n");
  expect(carLyricsTexts).toContain("LYRICS // 大字驾驶歌词");
  expect(carLyricsTexts).toContain("返回曲目列表");
  await app.press("返回曲目列表");
  expect(app.texts().join("\n")).not.toContain("LYRICS // 大字驾驶歌词");

  // Cycle layout: Car -> Desktop -> Mobile
  await app.press("视图:车机模式");
  expect(app.texts().join("\n")).toContain("收藏夹列表");
  await app.press("视图:桌面模式");
  expect(app.texts().join("\n")).toContain("点击展开全屏播放与歌词");

  // Open Account / Settings panel in Mobile layout and verify App login, settings header & updater
  await app.press("登录/设置");
  const settingsTexts = app.texts().join("\n");
  expect(settingsTexts).toContain("系统设置与版本管理");
  expect(settingsTexts).toContain("B站账号登录");
  expect(settingsTexts).toContain("拉起 B站 App 登录");
  expect(settingsTexts).not.toContain("Cookie 登录");
  expect(settingsTexts).toContain("离线缓存与多端同步");
  expect(settingsTexts).toContain("应用更新（nsh/updater）");
  expect(settingsTexts).toContain("检查更新");
  await app.press("返回播放器");
  expect(app.texts().join("\n")).toContain("鱼骨头播放器");
});
