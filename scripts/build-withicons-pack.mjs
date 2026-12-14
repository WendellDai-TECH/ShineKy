// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

import fs from "node:fs";
import path from "node:path";
import zlib from "node:zlib";

const sourceRoot =
  process.env.WITHICONS_SOURCE_DIR ||
  path.join(process.env.TEMP || "/tmp", "shineky-withicons-072");
const outDir = path.resolve("src-tauri/assets/withicons");

const styleLabelZh = {
  line: "线性",
  solid: "实心",
  duo: "双色",
  suite: "套件",
  bento: "便当格",
  dock: "桌面 Dock",
  brutal: "粗野派",
  bauhaus: "包豪斯",
  clay: "粘土 3D",
  glass: "磨砂玻璃",
  liquid: "液态玻璃",
  chrome: "液态镀铬",
  soft3d: "柔和 3D",
  luxe: "奢华金边",
  skeuo: "拟物风",
  kawaii: "可爱风",
  plush: "毛绒感",
  sticker: "贴纸风",
  gloss: "光泽立体",
  pastel: "粉彩风",
  pixel: "像素风",
  retro: "复古 70s",
  sketch: "手绘草图",
  engrave: "版画雕刻",
  blueprint: "工程蓝图",
  anime: "二次元",
  gothic: "哥特彩窗",
  coquette: "蝴蝶结风",
  utsav: "印度节庆",
  rangoli: "蓝果丽",
  halloween: "万圣节",
  christmas: "圣诞节",
  lunar: "农历新年",
  valentine: "情人节",
};

const styleGroupMap = {
  line: "基础",
  solid: "基础",
  duo: "基础",
  suite: "基础",
  dock: "产品与桌面",
  bento: "产品与桌面",
  brutal: "产品与桌面",
  bauhaus: "产品与桌面",
  soft3d: "3D 与玻璃",
  clay: "3D 与玻璃",
  glass: "3D 与玻璃",
  liquid: "3D 与玻璃",
  chrome: "3D 与玻璃",
  luxe: "3D 与玻璃",
  skeuo: "3D 与玻璃",
  kawaii: "趣味",
  plush: "趣味",
  sticker: "趣味",
  gloss: "趣味",
  pastel: "趣味",
  pixel: "趣味",
  retro: "趣味",
  sketch: "艺术",
  engrave: "艺术",
  blueprint: "艺术",
  anime: "艺术",
  gothic: "艺术",
  coquette: "艺术",
  lunar: "节日",
  christmas: "节日",
  halloween: "节日",
  valentine: "节日",
  utsav: "节日",
  rangoli: "节日",
};

const styleDisplayOrder = [
  "dock",
  "soft3d",
  "clay",
  "liquid",
  "glass",
  "suite",
  "bento",
  "skeuo",
  "chrome",
  "luxe",
  "line",
  "solid",
  "duo",
  "kawaii",
  "sticker",
  "gloss",
  "pastel",
  "plush",
  "pixel",
  "retro",
  "brutal",
  "bauhaus",
  "anime",
  "sketch",
  "blueprint",
  "engrave",
  "gothic",
  "coquette",
  "lunar",
  "christmas",
  "halloween",
  "valentine",
  "utsav",
  "rangoli",
];

const categoryLabelZh = {
  actions: "常用操作",
  ai: "AI 人工智能",
  arrows: "箭头指示",
  avatars: "头像角色",
  charts: "图表数据",
  christmas: "圣诞节",
  commerce: "商业购物",
  communication: "通讯社交",
  development: "开发编程",
  devices: "设备硬件",
  education: "教育学习",
  files: "文件文档",
  food: "美食餐饮",
  halloween: "万圣节",
  health: "健康医疗",
  home: "家居生活",
  "indian-festivals": "印度节日",
  layout: "界面布局",
  "lunar-new-year": "农历新年",
  maps: "地图位置",
  media: "影音媒体",
  nature: "自然植物",
  navigation: "导航方向",
  objects: "日常物品",
  security: "安全隐私",
  sports: "运动健身",
  status: "状态提示",
  text: "文字排版",
  time: "时间日程",
  travel: "出行旅游",
  users: "用户人物",
  valentines: "情人节",
  weather: "天气气象",
};

const zhKeywordDict = {
  folder: "文件夹 目录",
  file: "文件 文档",
  rocket: "火箭 启动 加速",
  code: "代码 编程 开发",
  terminal: "终端 命令行 控制台",
  settings: "设置 齿轮 配置",
  cog: "设置 齿轮",
  gear: "设置 齿轮",
  music: "音乐 音频 歌曲",
  globe: "地球 网页 网站 浏览器 网络",
  browser: "浏览器 网页",
  calendar: "日历 日程 日期",
  book: "书籍 笔记 阅读 文档",
  notebook: "笔记本 笔记",
  mail: "邮件 邮箱",
  inbox: "收件箱 邮件",
  message: "消息 聊天 短信",
  chat: "聊天 对话",
  camera: "相机 拍照 摄影",
  video: "视频 录像 电影",
  film: "电影 影视",
  gamepad: "游戏 手柄",
  download: "下载",
  upload: "上传",
  cloud: "云 云盘 云端",
  bookmark: "书签 收藏",
  star: "星星 收藏 评分",
  heart: "心 喜欢 收藏",
  lock: "锁 密码 安全",
  key: "钥匙 密钥 密码",
  shield: "盾牌 安全 防护",
  sun: "太阳 浅色 日间",
  moon: "月亮 深色 夜间",
  search: "搜索 查找",
  home: "主页 首页 家",
  coffee: "咖啡 休息",
  cat: "猫 猫咪",
  dog: "狗 狗狗",
  bot: "机器人 AI",
  brain: "大脑 AI 智能",
  sparkles: "魔法 AI 闪光",
  wallet: "钱包 支付 财务",
  store: "商店 商城",
  cart: "购物车 购物",
  phone: "电话 手机",
  laptop: "笔记本 电脑",
  monitor: "显示器 屏幕 电脑",
  printer: "打印机 打印",
  database: "数据库 存储",
  server: "服务器 主机",
  cpu: "芯片 处理器 硬件",
  keyboard: "键盘 快捷键",
  mouse: "鼠标",
  headphones: "耳机 音频",
  brush: "画笔 设计 绘画",
  palette: "调色盘 主题 设计",
  scissors: "剪刀 裁剪",
  bell: "铃铛 通知 提醒",
  clock: "时钟 时间",
  alarm: "闹钟 提醒",
  flame: "火焰 热门",
  zap: "闪电 快速 闪启",
  wrench: "扳手 工具 维修",
  hammer: "锤子 工具 构建",
  trash: "回收站 删除 垃圾桶",
  copy: "复制 拷贝",
  link: "链接 网址",
  share: "分享 共享",
  user: "用户 账号 个人",
  users: "团队 群组 用户",
  map: "地图 导航",
  compass: "指南针 探索",
  plane: "飞机 航班 出行",
  car: "汽车 出行",
  gift: "礼物 礼包",
  trophy: "奖杯 成就",
  chart: "图表 统计 数据",
  calculator: "计算器",
  translate: "翻译 语言",
  wifi: "无线 网络 WiFi",
  bluetooth: "蓝牙",
  battery: "电池 电量",
  power: "电源 开关 退出",
  play: "播放",
  pause: "暂停",
  image: "图片 图像 相册",
  photo: "照片 图片",
};

function brotliCompress(buf) {
  return zlib.brotliCompressSync(buf, {
    params: {
      [zlib.constants.BROTLI_PARAM_MODE]: zlib.constants.BROTLI_MODE_TEXT,
      [zlib.constants.BROTLI_PARAM_QUALITY]: 11,
      [zlib.constants.BROTLI_PARAM_LGWIN]: 22,
    },
  });
}

const coreDist = path.join(sourceRoot, "pkg-core", "package", "dist");
const stylesRaw = JSON.parse(
  fs.readFileSync(path.join(coreDist, "styles.json"), "utf8"),
);
const iconsRaw = JSON.parse(
  fs.readFileSync(path.join(coreDist, "icons.json"), "utf8"),
);

const styleByName = new Map(stylesRaw.map((s) => [s.name, s]));
const orderedStyles = styleDisplayOrder
  .filter((name) => styleByName.has(name))
  .concat(
    stylesRaw
      .map((s) => s.name)
      .filter((name) => !styleDisplayOrder.includes(name)),
  )
  .map((name) => {
    const s = styleByName.get(name);
    return {
      name: s.name,
      title: s.title,
      label_zh: styleLabelZh[s.name] || s.title,
      group: styleGroupMap[s.name] || "其他",
      palette: Boolean(s.palette),
    };
  });

// Map style name -> directory containing its standalone SVGs
const styleSvgDirs = new Map();
for (const pkgName of ["core", "core-plus", "soft3d", "holiday"]) {
  const svgRoot = path.join(
    sourceRoot,
    `pkg-${pkgName}`,
    "package",
    "dist",
    "svg",
  );
  for (const style of fs.readdirSync(svgRoot)) {
    const full = path.join(svgRoot, style);
    if (fs.statSync(full).isDirectory()) {
      styleSvgDirs.set(style, full);
    }
  }
}

for (const st of orderedStyles) {
  if (!styleSvgDirs.has(st.name)) {
    throw new Error(`Missing SVG directory for style: ${st.name}`);
  }
}

const orderedIcons = [...iconsRaw]
  .sort((a, b) => a.name.localeCompare(b.name))
  .map((icon) => {
    const catZh = categoryLabelZh[icon.category] || icon.category;
    const zhExtra = new Set();
    for (const part of icon.name.split("-")) {
      if (zhKeywordDict[part]) zhExtra.add(zhKeywordDict[part]);
    }
    for (const tag of icon.tags || []) {
      const lower = String(tag).toLowerCase();
      if (zhKeywordDict[lower]) zhExtra.add(zhKeywordDict[lower]);
    }
    const qParts = [
      icon.name,
      icon.category,
      catZh,
      ...(icon.tags || []),
      ...(icon.aliases || []),
      ...zhExtra,
    ];
    const uniqueTokens = Array.from(
      new Set(
        qParts
          .join(" ")
          .toLowerCase()
          .split(/\s+/)
          .filter(Boolean),
      ),
    );
    return {
      name: icon.name,
      category: icon.category,
      category_zh: catZh,
      q: uniqueTokens.join(" "),
    };
  });

const categoryCounts = new Map();
for (const icon of orderedIcons) {
  categoryCounts.set(icon.category, (categoryCounts.get(icon.category) || 0) + 1);
}
const categories = Array.from(categoryCounts.entries())
  .map(([id, count]) => ({
    id,
    label_zh: categoryLabelZh[id] || id,
    count,
  }))
  .sort((a, b) => b.count - a.count || a.id.localeCompare(b.id));

fs.mkdirSync(outDir, { recursive: true });

const metaObj = {
  version: "0.7.2",
  styles: orderedStyles,
  categories,
  icons: orderedIcons,
};
const metaRaw = Buffer.from(JSON.stringify(metaObj));
const metaBr = brotliCompress(metaRaw);
fs.writeFileSync(path.join(outDir, "meta.json.br"), metaBr);
console.log(
  `meta.json.br: raw=${Math.round(metaRaw.length / 1024)}KB -> br=${Math.round(metaBr.length / 1024)}KB`,
);

let totalRaw = metaRaw.length;
let totalBr = metaBr.length;

for (const st of orderedStyles) {
  const dir = styleSvgDirs.get(st.name);
  const svgs = new Array(orderedIcons.length);
  for (let i = 0; i < orderedIcons.length; i++) {
    const iconName = orderedIcons[i].name;
    const filePath = path.join(dir, `${iconName}.svg`);
    if (!fs.existsSync(filePath)) {
      throw new Error(`Missing SVG: ${st.name}/${iconName}.svg`);
    }
    const svg = fs
      .readFileSync(filePath, "utf8")
      .trim()
      .replace(/ class="wm-[^"]*"/g, "");
    svgs[i] = svg;
  }
  const raw = Buffer.from(JSON.stringify(svgs));
  const br = brotliCompress(raw);
  fs.writeFileSync(path.join(outDir, `${st.name}.json.br`), br);
  totalRaw += raw.length;
  totalBr += br.length;
  console.log(
    `  ${st.name.padEnd(11)} ${String(svgs.length).padStart(4)} icons | raw=${String(Math.round(raw.length / 1024)).padStart(5)}KB -> br=${String(Math.round(br.length / 1024)).padStart(4)}KB`,
  );
}

console.log(
  `\nDONE: ${orderedStyles.length} styles x ${orderedIcons.length} icons = ${orderedStyles.length * orderedIcons.length} icons | total raw=${(totalRaw / 1048576).toFixed(2)}MB -> total br=${(totalBr / 1048576).toFixed(2)}MB`,
);
