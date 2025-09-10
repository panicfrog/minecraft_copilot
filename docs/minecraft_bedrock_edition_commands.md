### Minecraft Commands

#### 使用

1. 在服务器上直接执行  
2. 开启作弊模式：**server.properties** 设置 **allow-cheats=true**

---

#### 常用命令

- /op <player> 给一个用户 operator 权限  
- /deop <player> 移除一个用户的 operator 权限  
- /ban <player> 封禁一个用户  
- /pardon <player> 解除封禁  
- /kick <player> 踢掉一个用户  
- /tp <player> <target> 将一个玩家传送到另一个玩家/坐标  
- /gamemode <mode> <player> 改变一个玩家的游戏模式：survival / creative / adventure / spectator  
- /give <player> <item> [amount] 给玩家一定数量的物品  
- /clear <player> [item] 清空背包或移除指定物品  
- /time set <value> 设置时间（day / night / 数字刻度）  
- /weather <type> 修改天气：clear / rain / thunder  

---

#### 高级命令

- /whitelist <add/remove> <player> 将玩家加入/移除白名单  
- /list 查看当前在线玩家  
- /save-all 强制保存当前玩家和世界数据  
- /stop 安全地停止服务  
- /gamerule <rule> <value> 改变游戏规则（如 keepInventory true）  
- /difficulty <level> 改变游戏难度：peaceful / easy / normal / hard  
- /effect <player> <effect> <duration> 赋予用户状态（如速度、力量、夜视）  
- /xp <amount> <player> 给用户经验值  
- /summon <entity> [pos] 召唤生物或物品实体  
- /title <player> <action> <text> 在屏幕上显示大标题消息  
- /playsound <sound> <player> [pos] [volume] [pitch] 播放音效  

---

#### 世界编辑命令

- /setblock <pos> <block> 在指定位置放置方块  
- /fill <pos1> <pos2> <block> 填充区域为指定方块  
- /clone <begin> <end> <destination> 复制一个区域到目标位置  
- /locate <structure> 定位最近的结构（村庄、要塞等）  
- /structure <save/load> <name> 保存或加载结构（Bedrock 特有）  

---

#### 常见 Gamerule

- keepInventory true/false 死亡后是否保留物品  
- doDaylightCycle true/false 是否有昼夜变化  
- doWeatherCycle true/false 是否有天气变化  
- doMobSpawning true/false 是否生成生物  
- showCoordinates true/false 是否在屏幕显示坐标（Bedrock 常用）  

---

#### 常见物品清单（物品 ID）

**工具与武器**  
- diamond_sword 钻石剑  
- netherite_sword 下界合金剑  
- bow 弓  
- crossbow 弩  
- trident 三叉戟  
- shield 盾牌  
- fishing_rod 钓竿  
- shears 剪刀  
- flint_and_steel 打火石  

**工具（镐子 / 斧子 / 铲子 / 锄头）**  
- wooden_pickaxe 木镐  
- stone_pickaxe 石镐  
- iron_pickaxe 铁镐  
- diamond_pickaxe 钻石镐  
- netherite_pickaxe 下界合金镐  

- wooden_axe 木斧  
- stone_axe 石斧  
- iron_axe 铁斧  
- diamond_axe 钻石斧  
- netherite_axe 下界合金斧  

- wooden_shovel 木锹  
- stone_shovel 石锹  
- iron_shovel 铁锹  
- diamond_shovel 钻石锹  
- netherite_shovel 下界合金锹  

- wooden_hoe 木锄  
- stone_hoe 石锄  
- iron_hoe 铁锄  
- diamond_hoe 钻石锄  
- netherite_hoe 下界合金锄  

**桶与液体**  
- bucket 桶  
- water_bucket 水桶  
- lava_bucket 岩浆桶  
- milk_bucket 牛奶桶  

**盔甲**  
- diamond_helmet 钻石头盔  
- diamond_chestplate 钻石胸甲  
- diamond_leggings 钻石护腿  
- diamond_boots 钻石靴子  
- netherite_helmet 下界合金头盔  
- netherite_chestplate 下界合金胸甲  
- netherite_leggings 下界合金护腿  
- netherite_boots 下界合金靴子  

**建筑方块**  
- stone 石头  
- cobblestone 圆石  
- dirt 泥土  
- grass 草方块  
- sand 沙子  
- glass 玻璃  
- planks 木板  
- log 原木  
- obsidian 黑曜石  

**矿物与资源**  
- coal 煤炭  
- iron_ingot 铁锭  
- gold_ingot 金锭  
- diamond 钻石  
- netherite_ingot 下界合金锭  
- emerald 绿宝石  
- lapis_lazuli 青金石  

**食物**  
- apple 苹果  
- golden_apple 金苹果  
- enchanted_golden_apple 附魔金苹果  
- bread 面包  
- cooked_beef 牛排  
- cooked_chicken 烤鸡  
- cooked_porkchop 烤猪排  
- carrot 胡萝卜  
- potato 土豆  

**红石相关**  
- redstone 红石粉  
- redstone_torch 红石火把  
- lever 拉杆  
- button 按钮  
- piston 活塞  
- sticky_piston 粘性活塞  
- observer 侦测器  
- dispenser 发射器  
- dropper 投掷器  

**特殊物品**  
- ender_pearl 末影珍珠  
- eye_of_ender 末影之眼  
- blaze_rod 烈焰棒  
- totem_of_undying 不死图腾  
- elytra 鞘翅  
- nether_star 下界之星  
- beacon 信标  
