0107EE00: 0100000a beq      #0x107ee0c
0107EE04: 0600a0e1 mov      r0, r6
0107EE08: 1422e0eb bl       #0x887660
0107EE0C: d8039fe5 ldr      r0, [pc, #0x3d8]
0107EE10: d8239fe5 ldr      r2, [pc, #0x3d8]
0107EE14: 006099e5 ldr      r6, [sb]
0107EE18: 871308e3 movw     r1, #0x8387
0107EE1C: 00709fe7 ldr      r7, [pc, r0]
0107EE20: 02409fe7 ldr      r4, [pc, r2]
0107EE24: 010056e3 cmp      r6, #1
0107EE28: 86130803 movweq   r1, #0x8386
0107EE2C: 000097e5 ldr      r0, [r7]
0107EE30: 0420a0e1 mov      r2, r4
0107EE34: c94ec3eb bl       #0x152960
0107EE38: 0050a0e1 mov      r5, r0
0107EE3C: 000097e5 ldr      r0, [r7]
0107EE40: 891308e3 movw     r1, #0x8389
0107EE44: 010056e3 cmp      r6, #1
0107EE48: 0420a0e1 mov      r2, r4
0107EE4C: 88130803 movweq   r1, #0x8388
0107EE50: c24ec3eb bl       #0x152960
0107EE54: 0060a0e1 mov      r6, r0
0107EE58: 000055e3 cmp      r5, #0
0107EE5C: 00005613 cmpne    r6, #0
0107EE60: 0700000a beq      #0x107ee84
0107EE64: 640301e3 movw     r0, #0x1364
0107EE68: 005088e7 str      r5, [r8, r0]
0107EE6C: 0500a0e1 mov      r0, r5
0107EE70: f421e0eb bl       #0x887648
0107EE74: 28060be3 movw     r0, #0xb628
0107EE78: 006088e7 str      r6, [r8, r0]
0107EE7C: 0600a0e1 mov      r0, r6
0107EE80: f021e0eb bl       #0x887648
0107EE84: 000055e3 cmp      r5, #0
0107EE88: 0100000a beq      #0x107ee94
0107EE8C: 0500a0e1 mov      r0, r5
0107EE90: f221e0eb bl       #0x887660
0107EE94: 000056e3 cmp      r6, #0
0107EE98: 0100000a beq      #0x107eea4
0107EE9C: 0600a0e1 mov      r0, r6
0107EEA0: ee21e0eb bl       #0x887660
0107EEA4: 48039fe5 ldr      r0, [pc, #0x348]
0107EEA8: 48239fe5 ldr      r2, [pc, #0x348]
0107EEAC: 006099e5 ldr      r6, [sb]
0107EEB0: 7d1308e3 movw     r1, #0x837d
0107EEB4: 00709fe7 ldr      r7, [pc, r0]
0107EEB8: 02409fe7 ldr      r4, [pc, r2]
0107EEBC: 010056e3 cmp      r6, #1
0107EEC0: 7c130803 movweq   r1, #0x837c
0107EEC4: 000097e5 ldr      r0, [r7]
0107EEC8: 0420a0e1 mov      r2, r4
0107EECC: a34ec3eb bl       #0x152960
0107EED0: 0050a0e1 mov      r5, r0
0107EED4: 000097e5 ldr      r0, [r7]
0107EED8: 7f1308e3 movw     r1, #0x837f
0107EEDC: 010056e3 cmp      r6, #1
0107EEE0: 0420a0e1 mov      r2, r4
0107EEE4: 7e130803 movweq   r1, #0x837e
0107EEE8: 9c4ec3eb bl       #0x152960
0107EEEC: 0060a0e1 mov      r6, r0
0107EEF0: 000055e3 cmp      r5, #0
0107EEF4: 00005613 cmpne    r6, #0
0107EEF8: 0b00000a beq      #0x107ef2c
0107EEFC: f8029fe5 ldr      r0, [pc, #0x2f8]
0107EF00: 0510a0e1 mov      r1, r5
0107EF04: 00409fe7 ldr      r4, [pc, r0]
0107EF08: 000094e5 ldr      r0, [r4]
0107EF0C: 719ecaeb bl       #0x3268d8
0107EF10: 581301e3 movw     r1, #0x1358
0107EF14: 010088e7 str      r0, [r8, r1]
0107EF18: 0610a0e1 mov      r1, r6
0107EF1C: 000094e5 ldr      r0, [r4]
0107EF20: 6c9ecaeb bl       #0x3268d8
0107EF24: 24160be3 movw     r1, #0xb624
0107EF28: 010088e7 str      r0, [r8, r1]
0107EF2C: 000055e3 cmp      r5, #0
0107EF30: 0100000a beq      #0x107ef3c
0107EF34: 0500a0e1 mov      r0, r5
0107EF38: c821e0eb bl       #0x887660
0107EF3C: 000056e3 cmp      r6, #0
0107EF40: 0100000a beq      #0x107ef4c
0107EF44: 0600a0e1 mov      r0, r6
0107EF48: c421e0eb bl       #0x887660
0107EF4C: 600301e3 movw     r0, #0x1360
0107EF50: 04808de5 str      r8, [sp, #4]
0107EF54: 00908de5 str      sb, [sp]
0107EF58: a0129fe5 ldr      r1, [pc, #0x2a0]
0107EF5C: 0050a0e3 mov      r5, #0
0107EF60: 000088e0 add      r0, r8, r0
0107EF64: 08008de5 str      r0, [sp, #8]
0107EF68: 000099e5 ldr      r0, [sb]
0107EF6C: 01108fe0 add      r1, pc, r1
0107EF70: 010050e3 cmp      r0, #1
0107EF74: 0000a0e3 mov      r0, #0
0107EF78: 01000013 movwne   r0, #1
0107EF7C: 800160e0 rsb      r0, r0, r0, lsl #3
0107EF80: 007181e0 add      r7, r1, r0, lsl #2
0107EF84: 78029fe5 ldr      r0, [pc, #0x278]
0107EF88: 00809fe7 ldr      r8, [pc, r0]
0107EF8C: 74029fe5 ldr      r0, [pc, #0x274]
0107EF90: 00b09fe7 ldr      fp, [pc, r0]
0107EF94: 70029fe5 ldr      r0, [pc, #0x270]
0107EF98: 00909fe7 ldr      sb, [pc, r0]
0107EF9C: 6c029fe5 ldr      r0, [pc, #0x26c]
0107EFA0: 00009fe7 ldr      r0, [pc, r0]
0107EFA4: 08a080e2 add      sl, r0, #8
0107EFA8: 051197e7 ldr      r1, [r7, r5, lsl #2]
0107EFAC: 010071e3 cmn      r1, #1
0107EFB0: 1200000a beq      #0x107f000
0107EFB4: 000098e5 ldr      r0, [r8]
0107EFB8: 0b20a0e1 mov      r2, fp
0107EFBC: 674ec3eb bl       #0x152960
0107EFC0: 0040a0e1 mov      r4, r0
0107EFC4: 000054e3 cmp      r4, #0
0107EFC8: 0c00000a beq      #0x107f000
0107EFCC: 000099e5 ldr      r0, [sb]
0107EFD0: 0420a0e1 mov      r2, r4
0107EFD4: 0530a0e1 mov      r3, r5
0107EFD8: 001090e5 ldr      r1, [r0]
0107EFDC: 2c6091e5 ldr      r6, [r1, #0x2c]
0107EFE0: 08109de5 ldr      r1, [sp, #8]
0107EFE4: 0ca08de5 str      sl, [sp, #0xc]
0107EFE8: 001091e5 ldr      r1, [r1]
0107EFEC: 10108de5 str      r1, [sp, #0x10]
0107EFF0: 0c108de2 add      r1, sp, #0xc
0107EFF4: 36ff2fe1 blx      r6
0107EFF8: 0400a0e1 mov      r0, r4
0107EFFC: 9721e0eb bl       #0x887660
0107F000: 015085e2 add      r5, r5, #1
0107F004: 070055e3 cmp      r5, #7
0107F008: e6ffff1a bne      #0x107efa8
0107F00C: 00509de5 ldr      r5, [sp]
0107F010: 00229fe5 ldr      r2, [pc, #0x200]
0107F014: 8d1308e3 movw     r1, #0x838d
0107F018: 000095e5 ldr      r0, [r5]
0107F01C: 02209fe7 ldr      r2, [pc, r2]
0107F020: 010050e3 cmp      r0, #1
0107F024: e8019fe5 ldr      r0, [pc, #0x1e8]
0107F028: 8c130803 movweq   r1, #0x838c
0107F02C: 00009fe7 ldr      r0, [pc, r0]
0107F030: 000090e5 ldr      r0, [r0]
0107F034: 494ec3eb bl       #0x152960
0107F038: 04709de5 ldr      r7, [sp, #4]
0107F03C: 0040a0e1 mov      r4, r0
0107F040: 000054e3 cmp      r4, #0
0107F044: 0400000a beq      #0x107f05c
0107F048: 0700a0e1 mov      r0, r7
0107F04C: 0410a0e1 mov      r1, r4
0107F050: 62c6bfeb bl       #0x709e0
0107F054: 0400a0e1 mov      r0, r4
0107F058: 8021e0eb bl       #0x887660
0107F05C: 000095e5 ldr      r0, [r5]
0107F060: b8219fe5 ldr      r2, [pc, #0x1b8]
0107F064: 8f1308e3 movw     r1, #0x838f
0107F068: 010050e3 cmp      r0, #1
0107F06C: a8019fe5 ldr      r0, [pc, #0x1a8]
0107F070: 02209fe7 ldr      r2, [pc, r2]
0107F074: 8e130803 movweq   r1, #0x838e
0107F078: 00009fe7 ldr      r0, [pc, r0]
0107F07C: 000090e5 ldr      r0, [r0]
0107F080: 364ec3eb bl       #0x152960
0107F084: 0040a0e1 mov      r4, r0
0107F088: 000054e3 cmp      r4, #0
0107F08C: 0400000a beq      #0x107f0a4
0107F090: 0700a0e1 mov      r0, r7
0107F094: 0410a0e1 mov      r1, r4
0107F098: 54c6bfeb bl       #0x709f0
0107F09C: 0400a0e1 mov      r0, r4
0107F0A0: 6e21e0eb bl       #0x887660
0107F0A4: 78019fe5 ldr      r0, [pc, #0x178]
0107F0A8: 78119fe5 ldr      r1, [pc, #0x178]
0107F0AC: 00009fe7 ldr      r0, [pc, r0]
0107F0B0: 01209fe7 ldr      r2, [pc, r1]
0107F0B4: 8a1308e3 movw     r1, #0x838a
0107F0B8: 000090e5 ldr      r0, [r0]
0107F0BC: 274ec3eb bl       #0x152960
0107F0C0: 0040a0e1 mov      r4, r0
0107F0C4: 000054e3 cmp      r4, #0
0107F0C8: 0400000a beq      #0x107f0e0
0107F0CC: 0700a0e1 mov      r0, r7
0107F0D0: 0410a0e1 mov      r1, r4
0107F0D4: 31c6bfeb bl       #0x709a0
0107F0D8: 0400a0e1 mov      r0, r4
0107F0DC: 5f21e0eb bl       #0x887660
0107F0E0: 44019fe5 ldr      r0, [pc, #0x144]
0107F0E4: 44119fe5 ldr      r1, [pc, #0x144]
0107F0E8: 00009fe7 ldr      r0, [pc, r0]
0107F0EC: 01209fe7 ldr      r2, [pc, r1]
0107F0F0: 8b1308e3 movw     r1, #0x838b
0107F0F4: 000090e5 ldr      r0, [r0]
0107F0F8: 184ec3eb bl       #0x152960
0107F0FC: 0040a0e1 mov      r4, r0
0107F100: 000054e3 cmp      r4, #0
0107F104: 0400000a beq      #0x107f11c
0107F108: 0700a0e1 mov      r0, r7
0107F10C: 0410a0e1 mov      r1, r4
0107F110: 2ac6bfeb bl       #0x709c0
0107F114: 0400a0e1 mov      r0, r4
0107F118: 5021e0eb bl       #0x887660
0107F11C: 10019fe5 ldr      r0, [pc, #0x110]
0107F120: 10119fe5 ldr      r1, [pc, #0x110]
0107F124: 00409fe7 ldr      r4, [pc, r0]
0107F128: 01209fe7 ldr      r2, [pc, r1]
0107F12C: 901308e3 movw     r1, #0x8390
0107F130: 000094e5 ldr      r0, [r4]
0107F134: 094ec3eb bl       #0x152960
0107F138: fc109fe5 ldr      r1, [pc, #0xfc]
0107F13C: 0050a0e1 mov      r5, r0
0107F140: 000094e5 ldr      r0, [r4]
0107F144: 01209fe7 ldr      r2, [pc, r1]
0107F148: 911308e3 movw     r1, #0x8391
0107F14C: 034ec3eb bl       #0x152960
0107F150: 0060a0e1 mov      r6, r0
0107F154: 000055e3 cmp      r5, #0
0107F158: 00005613 cmpne    r6, #0
0107F15C: 0300000a beq      #0x107f170
0107F160: 0700a0e1 mov      r0, r7
0107F164: 0510a0e1 mov      r1, r5
0107F168: 0620a0e1 mov      r2, r6
0107F16C: 2ac6bfeb bl       #0x70a1c
0107F170: 000055e3 cmp      r5, #0
0107F174: 0100000a beq      #0x107f180
0107F178: 0500a0e1 mov      r0, r5
0107F17C: 3721e0eb bl       #0x887660
0107F180: 000056e3 cmp      r6, #0
0107F184: 0100000a beq      #0x107f190
0107F188: 0600a0e1 mov      r0, r6
0107F18C: 3321e0eb bl       #0x887660
0107F190: 520607e3 movw     r0, #0x7652
0107F194: 0110a0e3 mov      r1, #1
0107F198: 0010c7e7 strb     r1, [r7, r0]
0107F19C: 0100a0e3 mov      r0, #1
0107F1A0: 14d08de2 add      sp, sp, #0x14
0107F1A4: f08fbde8 pop      {r4, r5, r6, r7, r8, sb, sl, fp, pc}
0107F1A8: 6ca17b00 rsbseq   sl, fp, ip, ror #2
0107F1AC: 58a77b00 rsbseq   sl, fp, r8, asr r7
0107F1B0: 24a17b00 rsbseq   sl, fp, r4, lsr #2
0107F1B4: d0a97b00 ldrsbteq sl, [fp], #-0x90
0107F1B8: 68b06200 rsbeq    fp, r2, r8, rrx
0107F1BC: cca07b00 rsbseq   sl, fp, ip, asr #1