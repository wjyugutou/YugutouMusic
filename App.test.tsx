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
  expect(carTexts).toContain("车机模式");
  expect(carTexts).toContain("正在驾驶播放");

  // Toggle right large-type car lyrics view via the left compact lyrics card
  await app.press("label:切换右侧大字歌词视图");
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

  // Toggle expandable full-width mobile search bar on and back off
  await app.press("label:搜索曲目");
  await app.type("搜索歌名、歌手、BV号...", "晴天");
  await app.press("label:搜索曲目");
  await expect(app.type("搜索歌名、歌手、BV号...", "周杰伦")).rejects.toMatchObject({
    code: "ERR_NSH_TEST_NOT_FOUND",
  });

  // Open Account / Settings panel in Mobile layout and verify redesigned mobile settings header & sections
  await app.press("label:登录/设置");
  const settingsTexts = app.texts().join("\n");
  expect(settingsTexts).toContain("SYSTEM SETTINGS");
  expect(settingsTexts).toContain("系统设置与更新");
  expect(settingsTexts).toContain("B站账号登录");
  expect(settingsTexts).toContain("拉起 B站 App 登录");
  expect(settingsTexts).not.toContain("Cookie 登录");
  expect(settingsTexts).toContain("离线缓存管理");
  expect(settingsTexts).toContain("清理本地缓存 (含歌词)");
  expect(settingsTexts).toContain("应用更新");
  expect(settingsTexts).toContain("检查更新");

  // Verify 3-state theme appearance switcher (Dark -> Light -> Dark -> System)
  expect(settingsTexts).toContain("主题外观");
  expect(settingsTexts).toContain("TACTICAL 深色");
  await app.press("浅色");
  expect(app.texts().join("\n")).toContain("DAYLIGHT SETTINGS");
  expect(app.texts().join("\n")).toContain("DAYLIGHT 浅色");
  await app.press("深色");
  expect(app.texts().join("\n")).toContain("TACTICAL 深色");
  await app.press("跟随系统");

  await app.press("label:返回播放器");
  expect(app.texts().join("\n")).toContain("鱼骨头播放器");
});

test("mobile layout respects top and bottom safe area insets on Android", async () => {
  const app = await open(".", {
    platform: "android",
    width: 390,
    height: 844,
    safeArea: { top: 44, bottom: 24, left: 0, right: 0 },
  });

  const searchBox = app.layout("label:搜索曲目");
  const settingsBtnBox = app.layout("label:登录/设置");
  const miniPlayBox = app.layout("label:播放");
  expect(searchBox).not.toBeNull();
  expect(settingsBtnBox).not.toBeNull();
  expect(miniPlayBox).not.toBeNull();
  expect(searchBox!.y).toBeGreaterThanOrEqual(44);
  expect(settingsBtnBox!.y).toBeGreaterThanOrEqual(44);
  expect(miniPlayBox!.y + miniPlayBox!.height).toBeLessThanOrEqual(844 - 24);

  await app.press("label:登录/设置");
  const settingsTitleBox = app.layout("系统设置与更新");
  const backBtnBox = app.layout("label:返回播放器");
  expect(settingsTitleBox).not.toBeNull();
  expect(backBtnBox).not.toBeNull();
  expect(settingsTitleBox!.y).toBeGreaterThanOrEqual(44);
  expect(backBtnBox!.y).toBeGreaterThanOrEqual(44);
});
