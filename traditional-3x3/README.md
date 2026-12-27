# 单输入传统 3×3 活塞门

## 6×9×1 版本

Java 26.3，整个运动范围和拉杆都在 54 格内。关门为九块普通石英，开门通道净空。无需实体、黏液块、蜂蜜块、外部红石输入或手动补更新。投影保存为开门状态。顶部拉杆通电关门，断电开门。两程门洞均在第 36 游戏刻稳定，整机第 38 刻静止。建议间隔至少两秒（20 TPS）。左下红石粉保留十字形，投掷器保持空置。

| 投影 | 用料含拉杆 | 空投掷器 | 验证数据前缀 |
|---|---:|---:|---|
| [精简版，推荐](export/Quartz-3x3-54-Ferry-44-Java26.3.litematic) | 44 | 2 | ferry44 |
| [初版](export/Quartz-3x3-54-Ferry-Java26.3.litematic) | 45 | 3 | ferry54 |

两版各自通过了 [2,048 组区块内位置测试](results/ferry44.tiles.json)、[240 组红石粉更新顺序代表位置](results/ferry44.direct.orders.json)、[四向及镜像各 128 轮](results/ferry44.cycles.json)、[逐件搭建](results/ferry44.build.json)、[重载及等候](results/ferry44.stress.json)、[玩家交互与通行](results/ferry44.player.json)和[独立服务端 8 轮](results/ferry44.vanilla.json)。链接指向精简版。独立服务端用命令切换原装拉杆状态，玩家交互测试用服务端生存玩家空手点击。有限试验只覆盖受测条件，不代表任意环境或纪录认证。

[搜索器、输入集和复现方法](ferry/) · [早期搜索复盘](REVIEW.zh.md)。另修复了 driver48 长脉冲过早结束和空程序读回错列，外部端口试验单列。

安装下文的 Python 依赖后，在本目录执行第一行即可离线检查两份投影及其测试记录。其余命令用于原版复测，会重写对应报告。独立服务端还需依照文末说明接受协议。

```sh
python3 review/ferry_check.py
bash setup.sh
python3 review/ferry_check.py results/ferry44.json export/Quartz-3x3-54-Ferry-44-Java26.3.litematic build audit stress hall player tiles cycles
python3 sweep.py ferry44 direct
python3 dedicated.py results/ferry44.json 8 --lever
```

## 7×8×1 版本

三版均使用 11 只黏性活塞，门面为 9 块石英，无黏液块、蜂蜜块和实体。投影保存为开门、断电状态。顶部拉杆通电关门，等待复位后再切换，投掷器保持空置。

| Java 26.3 投影 | 含拉杆用料 | 红石粉 | 门洞稳定，关 / 开 | 整机静止，关 / 开 |
|---|---:|---:|---:|---:|
| [n42 完整石英框](export/Quartz-3x3-56-NoDust-FullFrame-Java26.3.litematic) | 42 | 0 | 17 / 31 gt | 21 / 33 gt |
| [n40 精简](export/Quartz-3x3-56-NoDust-Java26.3.litematic) | 40 | 0 | 15 / 29 gt | 19 / 31 gt |
| [q56 完整石英框](export/Quartz-3x3-q56-Java26.3.litematic) | 43 | 2 | 15 / 29 gt | 17 / 31 gt |

按[社区规则 §4.2](https://docs.google.com/document/d/1kDNXIvQ8uAMU5qRFXIk6nLxbVliIjcMu1MjHjLJrRH4/mobilebasic)排除输入设备，逐游戏刻合并机构和石英的活动范围，三版都是 7×8×1。投影另含位于顶端的拉杆，因此选区显示 7×9×1。时间取直接拉杆测试，20 gt 约为 1 秒，未采用排行榜测速裁定。

n40 开门时左上内框露出一个侦测器。两版无粉门有朝外观察的侦测器，邻近方块请保持静止。测试覆盖普通走廊墙面，没有保证任意外部更新、运行中区块卸载、服务器插件或其他版本。

[实验记录](RESEARCH.md)另列手动多次操作的 49 格样机和五组需要外部信号的机芯，均未达到单输入完整门要求。

## 验证范围

- [results](results/) 下每个前缀对应一种设计。文件名无后缀、带 `-closed` 的 JSON 分别为开门与闭门状态。门洞左下角为原点，向上为 y 正方向。以下三版设计基于 vjeux 的 e78s，改动与许可见[实验记录](RESEARCH.md)。
- `audit` 和 `hall` 记录逐刻包围盒、复位、重载及石英和黑曜石走廊。 `build` 记录物品放置和临时支撑。 `player` 使用服务端生存玩家空手交互和碰撞测试，未启动图形客户端。
- 每版 `stress` 覆盖四个旋转、镜像与否、直接和远程两种输入，共 16 组，每组 64 轮。`matrix` 另测 72 组位置与输入组合。
- 两版无粉门的 `tiles` 各测 4096 组，覆盖 16×16 区块内坐标、四向、镜像和两种输入，高度分散取样。q56 的两份 `orders` 各测 968 个真实位置，覆盖默认红石粉邻居顺序模型中的四向各 2²⁰ 种余数。有限覆盖不能证明任意世界坐标均成立。
- `vanilla` 在本机全新超平坦世界、原版独立服务端以中继器输入另测 q56 四轮、n40 和 n42 各五轮。上述其他动态测试使用[服务端类测试桥](vendor/)。

## 复测

在本目录运行，推荐 Python 3.11 及独立虚拟环境。以下只检查投影与报告的一致性，无需下载游戏。

```sh
python3 -m pip install nbtlib==2.0.4 litemapy==0.11.0b0
python3 check-files.py
```

再次实测使用 Linux x86-64、curl、unzip。初始化脚本下载并校验 Temurin 25 和原版 Java 26.3 服务端，在本地构建测试桥。以下命令会更新对应报告或重新导出投影，建议在工作副本内执行。

```sh
bash setup.sh
python3 check56.py results/n42.json 64
python3 tilecheck.py results/n42.json
python3 check56.py results/n40.json 64
python3 tilecheck.py results/n40.json
python3 check56.py results/q56.json 64
python3 sweep.py q56 direct remote
python3 mechanics.py
```

`sweep.py` 默认续跑。全量重测前把两份 `q56.*.orders.json` 移至其他目录。使用独立服务端需自行阅读并接受 [Minecraft EULA](https://www.minecraft.net/eula)，在本机 `.runtime/dedicated/eula.txt` 记录同意，再执行 `python3 dedicated.py results/n42.json 5` 等。仓库不分发游戏、JDK、EULA 接受记录或第三方图片。
