# 本地 Minecraft 测试桥

`bridge/` 中的 Java 源码、日志配置和许可证来自 Christopher Chedeau（vjeux）的 [redstonepedia](https://github.com/vjeux/redstonepedia/tree/f0f452eba450a2b64aa259b4f1cf39c0595ecc0a)，固定版本 `f0f452eba450a2b64aa259b4f1cf39c0595ecc0a`，许可证为 [MIT](bridge/LICENSE)。本地逐文件比对了上游 `bridge/src/dev/vjeux/mctas/bridge/*.java`、`bridge/resources/mctas-log4j2.xml` 及仓库根目录的 LICENSE。保留其原文。

`setup.sh` 编译时在工作目录生成 Protocol.java 副本，注册一条调用本项目 [PlayerProbe.java](../checks/PlayerProbe.java) 的指令。模拟网络接收端沿用上游 Sandbox.addPlayer 的写法。测试桥借原版服务端类计算活塞、准连接、邻接更新及物品放置，通过标准输入输出调用。一台常驻 JVM 可用来评估一批候选。世界加载、清场、运行时钟与玩家构造由测试桥管理，这一层和独立服务端实测分开记录。

项目没有分发 Minecraft、JDK、他人投影或社区照片。初始化下载 [Temurin 25.0.5.1+2](https://github.com/adoptium/temurin25-binaries/releases/tag/jdk-25.0.5.1%2B2) 与 [Mojang 26.3 服务端](https://piston-data.mojang.com/v1/objects/33680f5f2ac32864d6d7cf5e56a705fdb3e05f4c/server.jar)，按固定摘要检查。代码在 Linux x86-64 验证。原版独立服务端只绑定 127.0.0.1，未修改 JAR。
