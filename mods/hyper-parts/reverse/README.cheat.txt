MHGU 1.4.0 / yuzu：任务初始狞猛部位自定义

目标 Title ID：0100770008DD8000
目标 Build ID：FB08F1D20FD1204F
本机游戏 main 已解密并核对，不适用于 Switch 日版 MHXX 或 3DS MHXX。

安装
1. 在 yuzu 中右键 MHGU → 打开 Mod 数据位置。
2. 从本包 yuzu_mods 中挑一个完整文件夹，复制到打开的位置。
   例如选择三怪示例后，结构为：
   0100770008DD8000/[三怪示例文件夹名]/cheats/FB08F1D20FD1204F.txt
3. 游戏属性中只勾选一个狞猛配置模组，关闭同类其他模组，重新启动游戏。
4. 在村庄/集会所、出发前启用；进入任务后使用指定的初始狞猛部位。
   已生成的怪物不保证立即改变。

常用配置
  yuzu_mods/000-三怪示例-雄火龙头＋脚B-雷狼龙手B＋尾-电龙头＋翼B：原三怪合并示例
    雄火龙头 + 脚B（原生部位4）
    雷狼龙手B（前肢、原生部位4）+ 尾
    电龙头 + 翼B（原生部位3）
  yuzu_mods/071-雷狼龙-头＋尾-em057_00-ID-1-4：雷狼龙开局头 + 尾（ID 1+4）
  其他配置见 preset_index.txt，部位候选见 hyper_parts_catalog*.txt。
  条目标题、模组文件夹及每个模组的“部位说明.txt”均标注具体部位。
  如已安装旧版，先关闭旧的狞猛配置模组，再安装并勾选新版对应文件夹。

yuzu 会自动执行同一个 cheat 文件里的所有方括号条目。
不要把整个 yuzu_mods 或 converted_sources 一起复制进去；只复制需要的一个模组。
converted_sources 保存原条目的逐项转换，供对照/手动摘取，不是直接安装目录。
hyper_parts.txt 和 zinogre_head_tail.txt 是对应单套代码；手动导入时将文件改名为
FB08F1D20FD1204F.txt 并放入 某模组/cheats/。
如果代码包含 block 1/2 等标题，需要保留全部 block；它们共同安装同一套配置。
每套配置现在分为代码安装、配置更新和hook发布等代码块，必须完整保留。
代码仅在原始hook存在时安装一次；同一配置稳定运行时不执行任何内存写入。
更换配置时关闭旧模组再开启新模组，记录先更新、数量最后发布；不会反复安装共用代码。
未知或通用版hook占用时，本版配置和恢复均拒绝写入。通用持续锁与本初始版不能同时启用。

恢复
关闭配置模组后重新启动游戏即可恢复原生。
运行中关闭模组不保证恢复已写入的程序指令；如有可用的运行中模组开关，
关闭配置后启用 restore-native-恢复原生部位 模组约1秒，再关闭它。
恢复不会立即改变现有怪物已经选好的狞猛部位。
恢复只还原本版拥有的hook，不覆盖其他模组；恢复模组与配置模组不能同时启用。

自定义多个怪物（在原工作区根目录执行）
  python scripts/make_switch_hyper_parts_cheat.py --monster em057_00 --group0 1 --group1 4 --output yuzu_cheats/my_hyper/cheats/FB08F1D20FD1204F.txt
  python scripts/make_switch_hyper_parts_cheat.py --config yuzu_cheats/hyper_parts/hyper_parts_example.json --output yuzu_cheats/my_hyper/cheats/FB08F1D20FD1204F.txt
  python scripts/make_switch_hyper_parts_cheat.py --list --rank g
  python scripts/make_switch_hyper_parts_cheat.py --all
group0/group1 填 DouMouKaID 或 native；一个分组只能选择一个合法候选。
--rank both/high/g 验证候选合法性，不会限制运行时任务位阶。
若实际怪物资源缺少指定的 ID+组+部位签名，则保留原生选择。

行为
只修改初始选择及游戏 reset 清空ID后的重新选择。
未配置形态、普通怪、指定 native 的组均保留原生行为。
保留战斗中按血量/动作条件触发的狞猛部位轮换；不会将普通怪变为狞猛怪。
A/B 是原生部位索引标签，尚未核实画面左右方向。
手表示前肢，脚表示后肢/腿；翼、钳、镰爪等保留该怪物的具体器官名。
同一原生部位覆盖多个区域时使用复合名称，不强行归成头/手/脚之一。
部位命名证据见 anatomy_evidence.json。

验证记录
  analysis/mhgu_hyper_parts_optimized_conversion.json：当前3DS原条目映射、Build ID、88资源对比
  analysis/mhgu_hyper_parts_optimized_validation.json：当前MHGU ARM与全部模组安装/更新/恢复验证
  analysis/mhgu_hyper_parts_optimized_selector_disasm.txt：未改变的164字节共用ARM核心
  analysis/mhgu_hyper_parts_yuzu_runtime_validation.json：旧版真实yuzu加载记录，保留作历史证据
  analysis/mhgu_hyper_anatomy_label_validation.json：部位命名与数值代码一致性
  analysis/mhgu_hyper_anatomy_cross_platform.json：44种Switch/3DS部位资源逐字节对照
  analysis/mhgu_hyper_selector_disasm.txt：原生选择器及补丁反汇编
共用ARM核心及初始/原生轮换/reset语义保持原样；119套配置及恢复模组保留原目录与部位名称。
每个block重置共享R0，避免60FPS指针代码残留偏移；64位比较后写入压缩最大44形态配置。
每条block不超过256 opcode words，整套最大配置不超过1024。
旧版ARM/真实yuzu报告对应旧VM代码，不能代替当前优化版的验证报告。
画面中的特效、动作和联机效果需要游戏内验证；ARM测试替代特效创建/销毁函数。
