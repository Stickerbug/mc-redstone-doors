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
