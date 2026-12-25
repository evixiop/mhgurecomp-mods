"""MHGU 1.4.0 金手指 / Forge 插件研究的 Python 公共库。

安装(一次, 在仓库根目录、conda 环境 mh 中):

    python -m pip install -e . --no-build-isolation

之后任何目录下的脚本和测试都能 `import mhgu`。

模块:
    paths        仓库与解包产物路径、Title/Build ID、共享 Forge target 路径等常量
    forge_build  Forge-RS 插件公共构建与 ELF -> NRO 打包工具链, 也可 `python -m mhgu.forge_build`
    menu_font    Forge 插件中文菜单字体子集裁切与校验
    image        main 内存镜像读取、段划分、ARM 指令扫描与反汇编
    plcmd        玩家动作指令表(rPlBaseCmd)解析
    yuzu_mem     Windows 下读写 yuzu 进程内存(实时调试)
    gdbstub      yuzu GDB stub 客户端(断点 / 观察点 / 追踪), 也可 `python -m mhgu.gdbstub`
"""
