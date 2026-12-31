import { expect, open, test } from "nsh/test";

test("verifies 3-device layouts and account settings without demo playlist or cookie login", async () => {
  const app = await open(".");
  const initialTexts = app.texts().join("\n");
  expect(initialTexts).toContain("鱼骨头播放器");
  expect(initialTexts).not.toContain("示例歌单");
  expect(initialTexts).not.toContain("紧凑档位");

  // 循环切换布局：自动适配 -> 车机模式（BYD Seal 06 EV 12.8" DiLink 100）
  await app.press("视图:自动适配");
  const carTexts = app.texts().join("\n");
  expect(carTexts).toContain("车机模式");
  expect(carTexts).toContain("正在驾驶播放");

  // 点击左侧紧凑歌词卡片切换右侧大字驾驶歌词视图
  await app.press("label:切换右侧大字歌词视图");
  const carLyricsTexts = app.texts().join("\n");
  expect(carLyricsTexts).toContain("LYRICS // 大字驾驶歌词");
  expect(carLyricsTexts).toContain("返回曲目列表");
  await app.press("返回曲目列表");
  expect(app.texts().join("\n")).not.toContain("LYRICS // 大字驾驶歌词");

  // 循环切换布局：车机模式 -> 桌面端 -> 移动端
  await app.press("视图:车机模式");
  expect(app.texts().join("\n")).toContain("收藏夹列表");
  await app.press("视图:桌面模式");
  expect(app.texts().join("\n")).toContain("点击展开全屏播放与歌词");

  // 展开并收起移动端全宽搜索栏
  await app.press("label:搜索曲目");
  await app.type("搜索歌名、歌手、BV号...", "晴天");
  await app.press("label:搜索曲目");
  await expect(app.type("搜索歌名、歌手、BV号...", "周杰伦")).rejects.toMatchObject({
    code: "ERR_NSH_TEST_NOT_FOUND",
  });

  // 在移动端布局打开账号/设置面板，校验新版移动端设置顶栏与各分区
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

  // 校验三态主题外观切换器（深色 -> 浅色 -> 深色 -> 跟随系统）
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

test("nav stack pops settings via native back on Android and Windows without trapping home", async () => {
  // Android 移动端：首页栈底不应被常驻 BackHandler 拦截
  const androidApp = await open(".", {
    platform: "android",
    width: 390,
    height: 844,
  });
  await expect(androidApp.back()).rejects.toMatchObject({
    code: "ERR_NSH_TEST_NO_BACK",
  });

  await androidApp.press("label:登录/设置");
  expect(androidApp.texts().join("\n")).toContain("系统设置与更新");

  await androidApp.back();
  expect(androidApp.texts().join("\n")).not.toContain("系统设置与更新");
  await expect(androidApp.back()).rejects.toMatchObject({
    code: "ERR_NSH_TEST_NO_BACK",
  });

  // Windows 桌面端：进入设置页后可通过原生返回出栈
  const winApp = await open(".", {
    platform: "windows",
    width: 1280,
    height: 800,
  });
  await expect(winApp.back()).rejects.toMatchObject({
    code: "ERR_NSH_TEST_NO_BACK",
  });

  await winApp.press("登录/设置");
  expect(winApp.texts().join("\n")).toContain("返回播放器");

  await winApp.back();
  expect(winApp.texts().join("\n")).not.toContain("返回播放器");
  await expect(winApp.back()).rejects.toMatchObject({
    code: "ERR_NSH_TEST_NO_BACK",
  });
});

test("mobile sheets and inline search consume back before leaving home", async () => {
  const app = await open(".", {
    platform: "android",
    width: 390,
    height: 844,
  });

  // 全屏播放 Sheet 优先响应返回并留在首页
  await app.press("点击展开全屏播放与歌词");
  expect(app.texts().join("\n")).toContain("PLAYING FROM");
  await app.back();
  expect(app.texts().join("\n")).not.toContain("PLAYING FROM");
  await expect(app.back()).rejects.toMatchObject({
    code: "ERR_NSH_TEST_NO_BACK",
  });

  // 收藏夹抽屉 Sheet 优先响应返回并留在首页
  await app.press("label:展开全部收藏夹");
  expect(app.texts().join("\n")).toContain("收藏夹列表");
  await app.back();
  expect(app.texts().join("\n")).not.toContain("收藏夹列表");
  await expect(app.back()).rejects.toMatchObject({
    code: "ERR_NSH_TEST_NO_BACK",
  });

  // 移动端全宽搜索栏由按需挂载的 BackHandler 收起
  await app.press("label:搜索曲目");
  await app.type("搜索歌名、歌手、BV号...", "夜曲");
  await app.back();
  await expect(app.type("搜索歌名、歌手、BV号...", "晴天")).rejects.toMatchObject({
    code: "ERR_NSH_TEST_NOT_FOUND",
  });
  await expect(app.back()).rejects.toMatchObject({
    code: "ERR_NSH_TEST_NO_BACK",
  });
});

test("switching layout mode while on settings route keeps nav stack consistent", async () => {
  const app = await open(".", {
    platform: "windows",
    width: 1280,
    height: 800,
  });

  await app.press("登录/设置");
  expect(app.texts().join("\n")).toContain("返回播放器");
  expect(app.texts().join("\n")).not.toContain("SYSTEM SETTINGS");

  // 在设置页内动态切换至移动端设置页，再切回桌面设置页
  await app.press("手机模式");
  expect(app.texts().join("\n")).toContain("SYSTEM SETTINGS");
  expect(app.texts().join("\n")).toContain("系统设置与更新");

  await app.press("label:桌面模式");
  expect(app.texts().join("\n")).not.toContain("SYSTEM SETTINGS");
  expect(app.texts().join("\n")).toContain("返回播放器");

  await app.back();
  expect(app.texts().join("\n")).not.toContain("返回播放器");
  await expect(app.back()).rejects.toMatchObject({
    code: "ERR_NSH_TEST_NO_BACK",
  });
});

test("car driving lyrics back handling isolates from settings route", async () => {
  const app = await open(".", {
    platform: "android",
    width: 1280,
    height: 720,
  });

  expect(app.texts().join("\n")).toContain("正在驾驶播放");

  // 打开大字驾驶歌词后，返回键直接收起歌词
  await app.press("label:切换右侧大字歌词视图");
  expect(app.texts().join("\n")).toContain("LYRICS // 大字驾驶歌词");
  await app.back();
  expect(app.texts().join("\n")).not.toContain("LYRICS // 大字驾驶歌词");
  await expect(app.back()).rejects.toMatchObject({
    code: "ERR_NSH_TEST_NO_BACK",
  });

  // 打开大字驾驶歌词期间进入设置页：第一次 back 退出设置页，第二次 back 才收起大字歌词
  await app.press("label:切换右侧大字歌词视图");
  expect(app.texts().join("\n")).toContain("LYRICS // 大字驾驶歌词");

  await app.press("登录/设置");
  expect(app.texts().join("\n")).toContain("返回播放器");

  await app.back();
  expect(app.texts().join("\n")).not.toContain("返回播放器");
  expect(app.texts().join("\n")).toContain("LYRICS // 大字驾驶歌词");

  await app.back();
  expect(app.texts().join("\n")).not.toContain("LYRICS // 大字驾驶歌词");
  await expect(app.back()).rejects.toMatchObject({
    code: "ERR_NSH_TEST_NO_BACK",
  });
});

test("BackHandler matches active layout and avoids ghost interception across layout switches", async () => {
  // 场景 1：车机模式打开大字驾驶歌词后切至手机模式，首页返回键不应被隐藏的歌词态误吞
  const carApp = await open(".", {
    platform: "android",
    width: 1280,
    height: 720,
  });

  await carApp.press("label:切换右侧大字歌词视图");
  expect(carApp.texts().join("\n")).toContain("LYRICS // 大字驾驶歌词");

  await carApp.press("登录/设置");
  await carApp.press("手机模式");
  expect(carApp.texts().join("\n")).toContain("SYSTEM SETTINGS");

  await carApp.back();
  expect(carApp.texts().join("\n")).toContain("点击展开全屏播放与歌词");
  expect(carApp.texts().join("\n")).not.toContain("LYRICS // 大字驾驶歌词");
  await expect(carApp.back()).rejects.toMatchObject({
    code: "ERR_NSH_TEST_NO_BACK",
  });

  // 场景 2：手机模式打开搜索栏后切至车机模式，首页不误吞返回键，且大字歌词可一次 back 关闭
  const mobileApp = await open(".", {
    platform: "android",
    width: 390,
    height: 844,
  });

  await mobileApp.press("label:搜索曲目");
  await mobileApp.type("搜索歌名、歌手、BV号...", "晴天");

  await mobileApp.press("label:登录/设置");
  await mobileApp.press("label:车机模式");
  expect(mobileApp.texts().join("\n")).toContain("返回播放器");

  await mobileApp.back();
  expect(mobileApp.texts().join("\n")).toContain("正在驾驶播放");
  await expect(mobileApp.back()).rejects.toMatchObject({
    code: "ERR_NSH_TEST_NO_BACK",
  });

  // 车机模式下再打开大字歌词，一次 back 直接收起大字歌词，不会被隐藏的手机搜索栏抢走
  await mobileApp.press("label:切换右侧大字歌词视图");
  expect(mobileApp.texts().join("\n")).toContain("LYRICS // 大字驾驶歌词");
  await mobileApp.back();
  expect(mobileApp.texts().join("\n")).not.toContain("LYRICS // 大字驾驶歌词");
  await expect(mobileApp.back()).rejects.toMatchObject({
    code: "ERR_NSH_TEST_NO_BACK",
  });
});
