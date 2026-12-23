import { expect, open, test } from "nsh/test";

test("loads demo playlist and verifies 3-device layouts and queue controls", async () => {
  const app = await open(".");
  expect(app.texts()).toContain("APM 收藏夹播放器");

  // Load built-in demo favorites playlist
  await app.press("示例歌单");
  const afterDemo = app.texts().join("\n");
  expect(afterDemo).toContain("夜に駆ける");
  expect(afterDemo).toContain("打上花火");

  // Cycle layout: Auto -> Car cockpit mode (BYD Seal 06 EV 12.8" DiLink 100)
  await app.press("视图:自动适配");
  const carTexts = app.texts().join("\n");
  expect(carTexts).toContain("海豹06EV 车机");
  expect(carTexts).toContain("正在驾驶播放");

  // Play and step to next track in Car cockpit mode
  await app.press("播放");
  expect(app.texts().join("\n")).toContain("暂停");
  await app.press("下一首");
  expect(app.texts().join("\n")).toContain("演示播放：打上花火");

  // Cycle layout: Car -> Desktop -> Mobile
  await app.press("视图:车机模式");
  expect(app.texts().join("\n")).toContain("Windows 桌面");
  await app.press("视图:桌面模式");
  expect(app.texts().join("\n")).toContain("Android 手机");

  // Open Account / Settings panel and return
  await app.press("登录/设置");
  expect(app.texts().join("\n")).toContain("B站账号登录");
  expect(app.texts().join("\n")).toContain("离线缓存与多端同步");
  await app.press("返回播放器");
  expect(app.texts().join("\n")).toContain("APM 收藏夹播放器");
});
