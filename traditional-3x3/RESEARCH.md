# 传统 3×3 搜索笔记

## 对照与归属

- [Redstone Squid 总榜](https://redstonesquid.com/records/java/14801-smallest-3x3-door)列出 door_maker 与 ganymede 的 7×7×1，49 格，使用实体。这里的 49 格实验从公开图像借鉴了顶部三活塞、左侧火把和底部横移的思路，右侧时序另行搜索。没有取得其原始投影或复刻出原作。
- Christopher Chedeau（vjeux）的 [redstonepedia](https://github.com/vjeux/redstonepedia/tree/f0f452eba450a2b64aa259b4f1cf39c0595ecc0a) 提供了测试桥、Rust 红石模拟器和公开的单宽 3×3 设计。[许可原文](vendor/bridge/LICENSE)适用于引入的上游代码、布局及其衍生部分。这里所有上游引用都固定到同一提交。
- `ref/h43.txt` 来自 [e78s 的 BEST.txt](https://github.com/vjeux/redstonepedia/blob/f0f452eba450a2b64aa259b4f1cf39c0595ecc0a/designs/piston-door-3x3/tracks/pockets/BEST.txt)。q56 改用石英、调整红石粉连接。n40 和 n42 在此机构基础上改接角落与底排，撤掉两处红石粉。`ref/h5.txt` 为较早的 [e78k 试验](https://github.com/vjeux/redstonepedia/blob/f0f452eba450a2b64aa259b4f1cf39c0595ecc0a/designs/piston-door-3x3/archive/e78k-h5-41b.txt)。
- `ref/a3s.*` 来自 [w86/wip](https://github.com/vjeux/redstonepedia/tree/f0f452eba450a2b64aa259b4f1cf39c0595ecc0a/designs/piston-door-3x3/tracks/w86/wip)。独立输入的 42 格机构与时序来自上游。q35 删掉三个静态地板块和一块拉杆垫块，保留相同动作。n48 是这里另测的窄边组合。上游[研究历史](https://github.com/vjeux/redstonepedia/blob/f0f452eba450a2b64aa259b4f1cf39c0595ecc0a/docs/history.md)记录了若干强限制下的不可行结果。不同门框、方块集合和动作上限的结果不能直接合并。

## 放宽机械控制能回答什么

[mechanics.py](mechanics.py) 在实际 Java 26.3 服务端类中按时间表在 z=1 临时放置、撤走红石块，允许同一座门有多个独立控制点。运动和碰撞由游戏本身处理。只给 z=0 的运动机构计体积，外部测试电源不算，n48 顶部的单个拉杆也按输入设备排除。

[复验记录](proof/mechanics.json)中的 7×5×1、7×6×1 和 6×8×1 各在四个水平朝向完成四轮，关门九格、开门净空，复位后逐格比较。每种布局在 `proof` 内另有初态、外部刺激和第一轮变化记录。q35 一共 13 只黏性活塞、9 块石英。35 只表征机构的活动包围盒。

只要允许任意独立控制，就能照搬这些测试中的有效激活时刻。故“49 以下连机械循环都做不到”已有反例。尚待解决的是如何把所有控制并入体积、从单个输入可靠产生这些动作。无法把某个脉冲序列接成真实线路，也不能推出这个尺寸整体无解。

## 搜索与复现

在该目录下运行。只需独立编译某个工具时可按下面各段分别操作。

**机械筛选**用 C++20。把石英、活塞、朝向编码为位集。分支包含短脉冲推出、伸出再回拉、推一列再拉回首块。 `strip.cpp` 从开门布局找一条关门路径，再寻找回路。`chamber.cpp` 把搜索缩小到底部三层，另跟踪可移动控制块和潜在供电位。下例枚举底部 14915 种候选，筛出 20 条可继续研究的机械组合。

```sh
mkdir -p work
g++ -std=c++20 -O3 motion/chamber.cpp -o work/chamber
work/chamber 4096 3 5 1 1 > work/floor.txt
g++ -std=c++20 -O3 motion/strip.cpp -o work/strip
work/strip 6 3 1 4000 648 10 > work/strip.txt
```

单次 BFS 有状态数量和深度上限，使用了固定库存、分区和供电剪枝。长时间保持伸出、同刻运动重叠及其他未建模行为可能改变可行性。空输出只说明这些尝试未命中。

**红石时序搜索**使用支持 edition 2024 的 Rust 与 Cargo。脚本稀疏检出上游 redsim 并编译，首轮需网络。l56 试改 56 格种子的局部方块，shuttle 可以固定两端侦测器的激活刻来隔离底部机构。下例用第一脉冲仅差 2 gt 的两种输入检查中心格。

```sh
bash fetch-sim.sh
optic/target/release/l56 ref/h43.txt 1 right
optic/target/release/shuttle one 'R.<uu>WFQ' 7,41 a
optic/target/release/shuttle one 'R.<uu>WFQ' 9,41 a
```

**49 格失败回归**保留了完整原版实验和两个近似筛选器。1.21.1 的火把邻居更新与 26.3 有差异，`prep-old.sh` 只对工作副本补充通知。它不会把 redsim 变成精确的旧版本模型。未初始化的音符盒乐器会在第一次更新时改变，曾导致第二个侦测脉冲只出现一次。grow49 在测试前先更新音符盒、红石粉和铁栏杆形状。

```sh
bash prep-old.sh
cargo build --release --manifest-path work/legacy/Cargo.toml --bin shuttle --bin grow49
work/legacy/target/release/shuttle cmp 'R.<uu>WFQF' '<.^^Iu'
work/legacy/target/release/grow49 scan '<.' '.L1234' '<^IF' 'LN^' 'I<' '^Qu'
```

在已按 README 完成 Java 初始化、单独同意 EULA 后，可运行以下原版 1.21.1 诊断。

```sh
bash fetch-121.sh
python3 realopen.py
```

[四向实测](proof/49-failure.txt)关门后，(1,0) 缺块，(1,−1) 多一块。脚本明确用命令修正这两格，再单独验证开门。这个布局只通过单边动作，不能计为完整门。两侧活塞同刻相争时，即使脉冲长度相同，其入队顺序也会改变最终结果。后续优先试错开两端或使用不依赖同刻优先级的结构。

各阶段分开保留。新候选应从同一初态连续关开，核对全部可动部件、门面和通道，再验证完整活动包围盒、输入方式、位置和朝向。模拟器的零误差候选仍需原版复测。

## 7×7 的双层储块实验

[手动样机投影](export/EXPERIMENT-3x3-49-Manual-3Clicks-Java26.3.litematic)将三块石英收在顶部，左右各两块，底部两块。底排用横向活塞把朝上的黏性活塞送到中央，配合第二级活塞取回中心石英。整机 37 块，含顶部拉杆。逐刻合并后机芯为 7×7×1，含拉杆的投影是 7×8×1。此结构无需实体、方块实体、黏液块或蜂蜜块。

**开门必须拨三次，不能作为单次操作纪录。** 关门拨一次。开门从第一次拨杆算起，在第 22 和第 31 游戏刻各拨一次。正常速度下两段间隔是 1.10 秒、0.45 秒。352 组时序中只有一组通过全部四向，手动失误可能破坏状态。这个实验独立于上文的旧版火把方案，目的是把机械复位和产生脉冲分开验证。

[独立服务端](proof/hand49-stock.json)用原版逐刻命令让外部中继器按指定时间切换，连续完成四轮。另见 [72 组连续十轮](proof/hand49.json)、[放置与重载](proof/hand49-build.json)、[生存玩家交互和通行](proof/hand49-player.json)、[时序范围](proof/hand49-window.json)。方向和位置测试只覆盖这些条件。

按 README 准备环境后，运行 `python3 hand49.py check` 比较投影与方块表，运行 `python3 hand49.py` 复查时序、放置和玩家交互。已同意 EULA 并配置本地独立服务端时，运行 `python3 hand49.py stock` 复测原版。

## 五组仍需外部信号的实验

五组机芯都能在 Java 26.3 的方块模拟中开关并复位。**它们还缺少能装进同一范围的控制线路，表格里的范围不能用于申报完整门纪录。** 每种分别测了四个朝向、八个位置，每处连续四轮或十轮。机芯范围合并了逐刻出现的方块，扣除拉杆和测试台信号。每次操作后还等待 70 游戏刻检查静止状态。

|机芯范围|额外信号点|关门额外次数|开门额外次数|关门与开门静止时间（游戏刻）|测试记录|
|---|---:|---:|---:|---:|---|
|8×6×1|3|5|6|67 / 52|[128 轮](proof/test-8x6.json)|
|9×6×1|2|3|5|59 / 66|[128 轮](proof/test-9x6.json)|
|6×9×1|4|0|5|43 / 56|[128 轮](proof/test-6x9.json)|
|7×7×1|2|4|4|56 / 56|[128 轮](proof/test-7x7.json)|
|7×7×1 单侦测点|1|3|3|48 / 60|[320 轮](proof/test-7x7-sensor.json)|

横置机芯将三块石英存放在门洞上方的同一行。左右两列各由三只活塞直接处理。关门时，顶上的横向活塞把石英逐块送到中间，下压活塞将它们送进门面。开门时，侧面活塞把另一只朝下的黏性活塞送到中间，让它取出第二块石英。这个过程中活塞要随石英一起移位。竖置的 6×9 版把这一组动作旋转到右边，底部有空间接回部分信号，关门已经能独立完成。

[测试程序](testpack.py)读取 `results/test-*.json`。前三种在侧面临时放置红石块。大写表示脉冲持续 2 游戏刻，小写持续 5 游戏刻，数字表示第一次带电的游戏刻。两组 7×7 则额外通知指定的侦测器，提前 2 游戏刻发送方块形状更新，数字表示预期的侦测器输出时刻。五组试验每次开门或关门还需拨一次拉杆。缺少这些额外动作，不能完成整套开关。

```sh
python3 testpack.py --small
python3 testpack.py
```

### 让开关共用同一套时序

[单侦测点样机](results/test-7x7-sensor.json)用顶部三只活塞处理上排，右沿的两次推拉处理门面中排靠右的两块石英，底排的活塞组可以整排横移。左侧朝上的黏性活塞负责把另一只朝右的黏性活塞放到合适的高度。后者进入门洞后能取出中心石英。只拨拉杆，关门后左中格会缺一块，开门时中心会被占用。

拨杆后第 30、34、42 游戏刻末，测试程序向 `(-2,3,0)` 的朝上侦测器发送形状更新。这只侦测器在第 32、36、44 游戏刻输出。开门和关门都用这一组时间。另一项[对照试验](proof/test-7x7-sensor-delay.json)在上述三个时刻直接修改 `(-2,4,0)` 已熄灭中继器的延迟，依次从 4 调至 3、2、4，由方块变化触发侦测器。此操作依赖测试程序，未实现自动控制。

[sensor49.rs](optic/src/bin/sensor49.rs)同时模拟两种初态。固定其余方块，只在这只侦测器上增加 0 至 3 次脉冲。限定开关程序相同，输出时刻从第 24 至 58 游戏刻中取整数，相邻脉冲至少间隔 4 游戏刻。含空程序共 4186 种，模拟器只筛出 `[32, 36, 44]`。这只说明在指定时间窗和方块布局下时序非常紧，无法推出其他布局的体积下界。

```sh
cd optic
cargo run --release --bin sensor49
```

### 从机械路径到控制线路

[center.cpp](motion/center.cpp) 只枚举中列和上下两条可用区域。每格用位掩码区分石英和四向活塞，搜索关与开两个方向，再检查共享的起点和终点。以下参数产生了 23 条候选，其中部分搜索触及上限，无法据此给出最小性证明。

```sh
g++ -std=c++20 -O3 motion/center.cpp -o work/cen
work/cen 10000 9 7 0 7 > work/centers.txt
```

[driver48.rs](optic/src/bin/driver48.rs) 同时修改控制方块和外部输入时刻。搜索时保留不同活塞动作、门面和复位状态，并优先减少要从外部控制的点。按前文准备 redsim 后，以下两组固定输入可复查 8×6 和 9×6。输出前三项分别为模拟器的错误分数、外控点数和两阶段外加脉冲总数。预期得到 `0 3 11` 和 `0 2 8`。Rust 只负责粗筛，实际方块行为须由 Java 复测。

```sh
cd optic
cargo build --release --bin driver48
target/release/driver48 slimone 10 '.>vF>>>v.^..sQv.L<<<L<L' A12,T21,A25,Y49,Y53 y17,A26,Y31,A33,Y38,A48
target/release/driver48 one 10 '^L>v<F<^FQs^sQvL<<<<<<N' A8,A29,A47 A15,A26,Y34,A36,A56
target/release/driver48 slimalt 123 300000 > ../work/driver-search.txt
```

## 其他公开资料

- [lemonnn-git 的投影合集](https://github.com/lemonnn-git/minecraft-piston-doors/tree/5307276d8910440ef91557b6973b673e992cf95e)收录 shinji 和 dividedbyzer0 的 0.3 秒 3×3。该投影选区为 3×9×10。速度方向可参考，选区尺寸不能作为最小体积对照。
- [jogobeny 的进化搜索](https://github.com/jogobeny/Minecraft-Piston-Door-Optimization-via-Evolutionary-Algorithms/tree/f0d66354d89517cd032a2ed75afb1a5ff957af24)研究 3×2。可借鉴按候选缓存评分、随机抽样选优的做法。对这里的任务，需要同时评分开、关和复位，并记录运动越界。
- [C6JW 的记录仓库](https://github.com/C6JW/redstone-records/tree/3f243a68dd47c21b4151bd879511776389f0032b)中查到的 3×3 为贴墙无痕类别，不能直接拿来比较普通 3×3 的最小体积。
