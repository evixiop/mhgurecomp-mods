0007DCC0: 31ff2fe1 blx      r1
0007DCC4: c0129fe5 ldr      r1, [pc, #0x2c0]
0007DCC8: 042090e5 ldr      r2, [r0, #4]
0007DCCC: 01109fe7 ldr      r1, [pc, r1]
0007DCD0: 041091e5 ldr      r1, [r1, #4]
0007DCD4: 010052e1 cmp      r2, r1
0007DCD8: 0500000a beq      #0x7dcf4
0007DCDC: 100090e5 ldr      r0, [r0, #0x10]
0007DCE0: 000050e3 cmp      r0, #0
0007DCE4: 0c00000a beq      #0x7dd1c
0007DCE8: 042090e5 ldr      r2, [r0, #4]
0007DCEC: 010052e1 cmp      r2, r1
0007DCF0: f9ffff1a bne      #0x7dcdc
0007DCF4: 000055e3 cmp      r5, #0
0007DCF8: 0700000a beq      #0x7dd1c
0007DCFC: 001099e5 ldr      r1, [sb]
0007DD00: ec0f95e5 ldr      r0, [r5, #0xfec]
0007DD04: 541091e5 ldr      r1, [r1, #0x54]
0007DD08: 010080e0 add      r0, r0, r1
0007DD0C: 5004e7e7 ubfx     r0, r0, #8, #8
0007DD10: 020000ea b        #0x7dd20
0007DD14: 0000a0e3 mov      r0, #0
0007DD18: 970000ea b        #0x7df7c
0007DD1C: 0000a0e3 mov      r0, #0
0007DD20: 2210dde5 ldrb     r1, [sp, #0x22]
0007DD24: 000081e0 add      r0, r1, r0
0007DD28: 2200cde5 strb     r0, [sp, #0x22]
0007DD2C: 0050a0e3 mov      r5, #0
0007DD30: 020b14e3 tst      r4, #0x800
0007DD34: 0a00001a bne      #0x7dd64
0007DD38: f050dbe1 ldrsh    r5, [fp]
0007DD3C: 010055e3 cmp      r5, #1
0007DD40: 070000ba blt      #0x7dd64
0007DD44: f40400e3 movw     r0, #0x4f4
0007DD48: 000086e0 add      r0, r6, r0
0007DD4C: 008a90ed vldr     s16, [r0]
0007DD50: c08ab5ee vcmpe.f32 s16, #0
0007DD54: 10faf1ee vmrs     apsr_nzcv, fpscr
0007DD58: 0600005a bpl      #0x7dd78
0007DD5C: 8b8a9fed vldr     s16, [pc, #0x22c]
0007DD60: 080000ea b        #0x7dd88
0007DD64: 000065e2 rsb      r0, r5, #0
0007DD68: b801cde1 strh     r0, [sp, #0x18]
0007DD6C: b200dbe1 ldrh     r0, [fp, #2]
0007DD70: ba01cde1 strh     r0, [sp, #0x1a]
0007DD74: 170000ea b        #0x7ddd8
0007DD78: 0600a0e1 mov      r0, r6
0007DD7C: 62d2ffeb bl       #0x7270c
0007DD80: 010010e3 tst      r0, #1
0007DD84: 818a9f1d vldrne   s16, [pc, #0x204]
0007DD88: 050c86e2 add      r0, r6, #0x500
0007DD8C: 105a01ee vmov     s2, r5
0007DD90: 000a90ed vldr     s0, [r0]
0007DD94: c11ab8ee vcvt.f32.s32 s2, s2
0007DD98: b200dbe1 ldrh     r0, [fp, #2]
0007DD9C: 400a38ee vsub.f32 s0, s16, s0
0007DDA0: 000a31ee vadd.f32 s0, s2, s0
0007DDA4: c00abdee vcvt.s32.f32 s0, s0
0007DDA8: ba01cde1 strh     r0, [sp, #0x1a]
0007DDAC: 101a10ee vmov     r1, s0
0007DDB0: 000051e3 cmp      r1, #0
0007DDB4: b811cde1 strh     r1, [sp, #0x18]
0007DDB8: 060000aa bge      #0x7ddd8
0007DDBC: 7110f0e6 uxtah    r1, r0, r1
0007DDC0: 0000a0e3 mov      r0, #0
0007DDC4: ba11cde1 strh     r1, [sp, #0x1a]
0007DDC8: 0118a0e1 lsl      r1, r1, #0x10
0007DDCC: b801cde1 strh     r0, [sp, #0x18]
0007DDD0: 010851e3 cmp      r1, #0x10000
0007DDD4: 680000ba blt      #0x7df7c
0007DDD8: 14109de5 ldr      r1, [sp, #0x14]
0007DDDC: b800a0e3 mov      r0, #0xb8
0007DDE0: 0c509be5 ldr      r5, [fp, #0xc]
0007DDE4: 0970a0e1 mov      r7, sb
0007DDE8: 8a1000e1 smlabb   r0, sl, r0, r1
0007DDEC: 981900e3 movw     r1, #0x998
0007DDF0: 019080e0 add      sb, r0, r1
0007DDF4: 0600a0e1 mov      r0, r6
0007DDF8: 0810a0e1 mov      r1, r8
0007DDFC: 96ccffeb bl       #0x7105c
0007DE00: 1910dbe5 ldrb     r1, [fp, #0x19]
0007DE04: 0220a0e3 mov      r2, #2
0007DE08: 400014e3 tst      r4, #0x40
0007DE0C: 18308de2 add      r3, sp, #0x18
0007DE10: 0c208de5 str      r2, [sp, #0xc]
0007DE14: 1720a0e3 mov      r2, #0x17
0007DE18: 10200013 movwne   r2, #0x10
0007DE1C: 010c14e3 tst      r4, #0x100
0007DE20: 02200013 movwne   r2, #2
0007DE24: 020c14e3 tst      r4, #0x200
0007DE28: 03008de8 stm      sp, {r0, r1}
0007DE2C: 2000a0e3 mov      r0, #0x20
0007DE30: 05200013 movwne   r2, #5
0007DE34: 010914e3 tst      r4, #0x4000
0007DE38: 241100e0 and      r1, r0, r4, lsr #2
0007DE3C: 08200013 movwne   r2, #8
0007DE40: 020715e3 tst      r5, #0x80000
0007DE44: a50700e0 and      r0, r0, r5, lsr #15
0007DE48: 011082e1 orr      r1, r2, r1
0007DE4C: 0820a0e3 mov      r2, #8
0007DE50: a4240200 andeq    r2, r2, r4, lsr #9
0007DE54: 021081e1 orr      r1, r1, r2
0007DE58: 0620a0e1 mov      r2, r6
0007DE5C: 000081e1 orr      r0, r1, r0
0007DE60: 0110a0e3 mov      r1, #1
0007DE64: 7000efe6 uxtb     r0, r0
0007DE68: 08008de5 str      r0, [sp, #8]
0007DE6C: 0900a0e1 mov      r0, sb
0007DE70: 5cab03eb bl       #0x168be8
0007DE74: 010014e3 tst      r4, #1
0007DE78: 0800001a bne      #0x7dea0
0007DE7C: 0600a0e1 mov      r0, r6
0007DE80: deca00eb bl       #0xb0a00
0007DE84: 0010a0e1 mov      r1, r0
0007DE88: 0000a0e3 mov      r0, #0
0007DE8C: 0020a0e3 mov      r2, #0
0007DE90: 0030a0e3 mov      r3, #0
0007DE94: 00008de5 str      r0, [sp]
0007DE98: 0900a0e1 mov      r0, sb
0007DE9C: 08ae03eb bl       #0x1696c4
0007DEA0: 14309de5 ldr      r3, [sp, #0x14]
0007DEA4: b800a0e3 mov      r0, #0xb8
0007DEA8: 8020a0e3 mov      r2, #0x80
0007DEAC: 040014e3 tst      r4, #4
0007DEB0: a42102e0 and      r2, r2, r4, lsr #3
0007DEB4: 8a3000e1 smlabb   r0, sl, r0, r3
0007DEB8: c819b0e5 ldr      r1, [r0, #0x9c8]!
0007DEBC: 021c8103 orreq    r1, r1, #0x200
0007DEC0: 00108005 streq    r1, [r0]
0007DEC4: 021081e1 orr      r1, r1, r2
0007DEC8: 0020a0e3 mov      r2, #0
0007DECC: 020014e3 tst      r4, #2
0007DED0: 101081e3 orr      r1, r1, #0x10
0007DED4: 001080e5 str      r1, [r0]
0007DED8: 000097e5 ldr      r0, [r7]
0007DEDC: 8a1080e0 add      r1, r0, sl, lsl #1
0007DEE0: 0c0b00e3 movw     r0, #0xb0c
0007DEE4: b02081e1 strh     r2, [r1, r0]
0007DEE8: 0400000a beq      #0x7df00
0007DEEC: 001097e5 ldr      r1, [r7]
0007DEF0: 8a1081e0 add      r1, r1, sl, lsl #1
0007DEF4: b000b1e1 ldrh     r0, [r1, r0]!
0007DEF8: 020080e3 orr      r0, r0, #2
0007DEFC: b000c1e1 strh     r0, [r1]