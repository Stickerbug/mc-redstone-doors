# 单输入传统 3×3 活塞门

[搜索复盘与可复现实验](REVIEW.zh.md)记录了局部评分为何会漏掉有效的组合、固定布局的收纳上限，以及如何检查原版复位。项目仍未验证小于 56 格的无实体单输入完整门。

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

- [results](results/) 下每个前缀对应一种设计。文件名无后缀、带 `-closed` 的 JSON 分别为开门与闭门状态。门洞左下角为原点，向上为 y 正方向。设计基于 vjeux 的 e78s，改动与许可见[实验记录](RESEARCH.md)。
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
