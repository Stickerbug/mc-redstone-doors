package dev.vjeux.mctas.bridge;
import com.google.gson.*;
import com.mojang.authlib.GameProfile;
import net.minecraft.world.phys.*;
import net.minecraft.server.level.*;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.entity.MoverType;
import net.minecraft.network.protocol.Packet;
import net.minecraft.world.level.GameType;
import net.minecraft.server.network.*;
import io.netty.channel.ChannelFutureListener;

/** Local synthetic player, no connection to any client. Uses the same dummy sink as Sandbox.addPlayer. */
final class PlayerProbe {
    private static Vec3 vec(JsonObject o, String key) {
        JsonArray a=o.getAsJsonArray(key);
        return new Vec3(a.get(0).getAsDouble(),a.get(1).getAsDouble(),a.get(2).getAsDouble());
    }
    static JsonObject run(SimServer server,Sandbox sb,JsonObject input) {
        GameProfile profile=new GameProfile(new java.util.UUID(11,26),"DoorProbe");
        ServerPlayer p=new ServerPlayer(server,sb.level,profile,ClientInformation.createDefault());
        net.minecraft.network.Connection sink=new net.minecraft.network.Connection(net.minecraft.network.protocol.PacketFlow.SERVERBOUND) {
            @Override public void send(Packet<?> packet,ChannelFutureListener listener,boolean flush) {}
        };
        new ServerGamePacketListenerImpl(server,sink,p,CommonListenerCookie.createInitial(profile,false)) {
            @Override public void send(Packet<?> packet,ChannelFutureListener listener) {}
        };
        p.snapTo(vec(input,"feet"),0,0);
        p.setGameMode(GameType.SURVIVAL);
        JsonObject out=new JsonObject();
        out.addProperty("clear",sb.level.noCollision(p));
        if(input.has("aim")) {
            Vec3 eye=p.getEyePosition(), aim=vec(input,"aim");
            Vec3 d=aim.subtract(eye);
            p.snapTo(p.position(),(float)Math.toDegrees(Math.atan2(-d.x,d.z)),(float)-Math.toDegrees(Math.atan2(d.y,d.horizontalDistance())));
            p.setYHeadRot(p.getYRot());
            HitResult hit=p.pick(p.blockInteractionRange(),1,false);
            if(hit instanceof BlockHitResult b && hit.getType()==HitResult.Type.BLOCK) {
                var pos=b.getBlockPos();
                out.addProperty("hit",pos.toShortString());
                out.addProperty("distance",eye.distanceTo(b.getLocation()));
                if(input.has("click")) {
                    var result=p.gameMode.useItemOn(p,sb.level,ItemStack.EMPTY,InteractionHand.MAIN_HAND,b);
                    out.addProperty("consumed",result.consumesAction());
                }
            }
        } else {
            // Apply short movement increments to vanilla collision code, with or without a jump.
            double vz=input.get("speed").getAsDouble();
            int jump=input.get("jump_step").getAsInt();
            double vy=-.08;
            p.setOnGround(true);
            double min=p.getY(),max=min;
            for(int i=0;i<32;i++) {
                if(i==jump && p.onGround())vy=.42;
                p.move(MoverType.SELF,new Vec3(0,vy,vz));
                if(p.verticalCollision)vy=0;
                vy=(vy-.08)*.98;
                min=Math.min(p.getY(),min);
                max=Math.max(p.getY(),max);
            }
            out.addProperty("end_z",p.getZ());out.addProperty("low_y",min);out.addProperty("high_y",max);
        }
        return out;
    }
}
