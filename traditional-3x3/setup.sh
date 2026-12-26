#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p .runtime/{jdk,classes,dedicated}
cd .runtime
if [[ ! -x jdk/bin/javac ]]; then
    curl -fLsS --retry 3 'https://github.com/adoptium/temurin25-binaries/releases/download/jdk-25.0.5.1%2B2/OpenJDK25U-jdk_x64_linux_hotspot_25.0.5.1_2.tar.gz' -o jdk.tar.gz
    echo '760f91b22c3efc9bd1b64ff950598231be82928cc807e30691a0e7a2995a62c0  jdk.tar.gz' | sha256sum -c -
    tar -xzf jdk.tar.gz -C jdk --strip-components=1
fi
if [[ ! -f server.jar ]] || ! echo '33680f5f2ac32864d6d7cf5e56a705fdb3e05f4c  server.jar' | sha1sum -c --status; then
    curl -fLsS --retry 3 https://piston-data.mojang.com/v1/objects/33680f5f2ac32864d6d7cf5e56a705fdb3e05f4c/server.jar -o server.jar
fi
echo '33680f5f2ac32864d6d7cf5e56a705fdb3e05f4c  server.jar' | sha1sum -c -
unzip -qo server.jar 'META-INF/versions/*' 'META-INF/libraries/*'
cp=$(find "$PWD/META-INF" -name '*.jar' -printf '%p:')
echo "${cp}$PWD/classes" >classpath
mkdir -p src
# Insert a protocol command into a local copy of the MIT harness only.
sed '/case "use" -> use(r);/a\            case "player_probe" -> PlayerProbe.run(this.server, sandbox(r), r);' ../vendor/bridge/Protocol.java >src/Protocol.java
jdk/bin/javac -proc:none -encoding UTF-8 -cp "$cp" -d classes $(find ../vendor/bridge -name '*.java' ! -name Protocol.java) src/Protocol.java ../checks/PlayerProbe.java
