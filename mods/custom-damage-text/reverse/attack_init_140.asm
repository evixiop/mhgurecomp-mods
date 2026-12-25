00168C00: 28a09d15 ldrne    sl, [sp, #0x28]
00168C04: 00005a13 cmpne    sl, #0
00168C08: 9e00000a beq      #0x168e88
00168C0C: 7c029fe5 ldr      r0, [pc, #0x27c]
00168C10: 0160a0e3 mov      r6, #1
00168C14: 1010c5e5 strb     r1, [r5, #0x10]
00168C18: 0c4085e5 str      r4, [r5, #0xc]
00168C1C: 6e10c5e5 strb     r1, [r5, #0x6e]
00168C20: 704085e5 str      r4, [r5, #0x70]
00168C24: 34809de5 ldr      r8, [sp, #0x34]
00168C28: 30909de5 ldr      sb, [sp, #0x30]
00168C2C: 0560c5e5 strb     r6, [r5, #5]
00168C30: 00009fe7 ldr      r0, [pc, r0]
00168C34: 000090e5 ldr      r0, [r0]
00168C38: 380b00eb bl       #0x16b920
00168C3C: b403c5e1 strh     r0, [r5, #0x34]
00168C40: 2cb09de5 ldr      fp, [sp, #0x2c]
00168C44: f000d7e1 ldrsh    r0, [r7]
00168C48: 100a00ee vmov     s0, r0
00168C4C: c00ab8ee vcvt.f32.s32 s0, s0
00168C50: 170a85ed vstr     s0, [r5, #0x5c]
00168C54: f200d7e1 ldrsh    r0, [r7, #2]
00168C58: 100a00ee vmov     s0, r0
00168C5C: c00ab8ee vcvt.f32.s32 s0, s0
00168C60: 180a85ed vstr     s0, [r5, #0x60]
00168C64: b400d7e1 ldrh     r0, [r7, #4]
00168C68: b803c5e1 strh     r0, [r5, #0x38]
00168C6C: 0600d7e5 ldrb     r0, [r7, #6]
00168C70: 3a00c5e5 strb     r0, [r5, #0x3a]
00168C74: 000050e3 cmp      r0, #0
00168C78: fe05a0e3 mov      r0, #0x3f800000
00168C7C: b810d7e1 ldrh     r1, [r7, #8]
00168C80: b613c5e1 strh     r1, [r5, #0x36]
00168C84: 0a10d7e5 ldrb     r1, [r7, #0xa]
00168C88: 3b10c5e5 strb     r1, [r5, #0x3b]
00168C8C: 0b10d7e5 ldrb     r1, [r7, #0xb]
00168C90: 3c10c5e5 strb     r1, [r5, #0x3c]
00168C94: 0c1097e5 ldr      r1, [r7, #0xc]
00168C98: 401085e5 str      r1, [r5, #0x40]
00168C9C: 101097e5 ldr      r1, [r7, #0x10]
00168CA0: 142097e5 ldr      r2, [r7, #0x14]
00168CA4: 4c2085e5 str      r2, [r5, #0x4c]
00168CA8: 481085e5 str      r1, [r5, #0x48]
00168CAC: 1810d7e5 ldrb     r1, [r7, #0x18]
00168CB0: b015c5e1 strh     r1, [r5, #0x50]
00168CB4: ba11d7e1 ldrh     r1, [r7, #0x1a]
00168CB8: b215c5e1 strh     r1, [r5, #0x52]
00168CBC: 1c10d7e5 ldrb     r1, [r7, #0x1c]
00168CC0: 5510c5e5 strb     r1, [r5, #0x55]
00168CC4: 3a60c505 strbeq   r6, [r5, #0x3a]
00168CC8: 0060a0e3 mov      r6, #0
00168CCC: 940085e5 str      r0, [r5, #0x94]
00168CD0: 980085e5 str      r0, [r5, #0x98]
00168CD4: bc69c5e1 strh     r6, [r5, #0x9c]
00168CD8: 1f00d7e5 ldrb     r0, [r7, #0x1f]
00168CDC: 9e00c5e5 strb     r0, [r5, #0x9e]
00168CE0: 0000e0e3 mvn      r0, #0
00168CE4: 9f60c5e5 strb     r6, [r5, #0x9f]
00168CE8: a00085e5 str      r0, [r5, #0xa0]
00168CEC: a460c5e5 strb     r6, [r5, #0xa4]
00168CF0: b66ac5e1 strh     r6, [r5, #0xa6]
00168CF4: b86ac5e1 strh     r6, [r5, #0xa8]
00168CF8: dd01d7e1 ldrsb    r0, [r7, #0x1d]
00168CFC: 000050e3 cmp      r0, #0
00168D00: 0600a0d1 movle    r0, r6
00168D04: 5600c5e5 strb     r0, [r5, #0x56]
00168D08: 5760c5e5 strb     r6, [r5, #0x57]
00168D0C: 5860c5e5 strb     r6, [r5, #0x58]
00168D10: 5960c5e5 strb     r6, [r5, #0x59]
00168D14: 1e00d7e5 ldrb     r0, [r7, #0x1e]
00168D18: 6c00c5e5 strb     r0, [r5, #0x6c]
00168D1C: 1e10d7e5 ldrb     r1, [r7, #0x1e]
00168D20: 010051e3 cmp      r1, #1
00168D24: 00000003 movweq   r0, #0
00168D28: 6c00c5e5 strb     r0, [r5, #0x6c]
00168D2C: 000000e3 movw     r0, #0
00168D30: c8024ce3 movt     r0, #0xc2c8
00168D34: 640085e5 str      r0, [r5, #0x64]
00168D38: 686085e5 str      r6, [r5, #0x68]
00168D3C: b069c5e1 strh     r6, [r5, #0x90]
00168D40: 5460c5e5 strb     r6, [r5, #0x54]
00168D44: b269c5e1 strh     r6, [r5, #0x92]
00168D48: 806085e5 str      r6, [r5, #0x80]
00168D4C: 7c6085e5 str      r6, [r5, #0x7c]
00168D50: 786085e5 str      r6, [r5, #0x78]
00168D54: 746085e5 str      r6, [r5, #0x74]
00168D58: 306085e5 str      r6, [r5, #0x30]
00168D5C: b46bc5e1 strh     r6, [r5, #0xb4]
00168D60: ac6085e5 str      r6, [r5, #0xac]
00168D64: b06085e5 str      r6, [r5, #0xb0]
00168D68: 0890c5e5 strb     sb, [r5, #8]
00168D6C: 6d80c5e5 strb     r8, [r5, #0x6d]
00168D70: 840095e5 ldr      r0, [r5, #0x84]
00168D74: 000050e3 cmp      r0, #0
00168D78: 0100000a beq      #0x168d84
00168D7C: 377a1ceb bl       #0x887660
00168D80: 846085e5 str      r6, [r5, #0x84]
00168D84: 0a00a0e1 mov      r0, sl
00168D88: 84a085e5 str      sl, [r5, #0x84]
00168D8C: 2d7a1ceb bl       #0x887648
00168D90: 88b085e5 str      fp, [r5, #0x88]
00168D94: 1000d5e5 ldrb     r0, [r5, #0x10]
00168D98: 060050e3 cmp      r0, #6
00168D9C: 1a00008a bhi      #0x168e0c
00168DA0: 0110a0e3 mov      r1, #1
00168DA4: 4f20a0e3 mov      r2, #0x4f
00168DA8: 110012e1 tst      r2, r1, lsl r0
00168DAC: 1600000a beq      #0x168e0c
00168DB0: 0c6095e5 ldr      r6, [r5, #0xc]
00168DB4: 000096e5 ldr      r0, [r6]
00168DB8: 141090e5 ldr      r1, [r0, #0x14]
00168DBC: 0600a0e1 mov      r0, r6
00168DC0: 31ff2fe1 blx      r1
00168DC4: c8109fe5 ldr      r1, [pc, #0xc8]
00168DC8: 042090e5 ldr      r2, [r0, #4]
00168DCC: 01109fe7 ldr      r1, [pc, r1]
00168DD0: 041091e5 ldr      r1, [r1, #4]
00168DD4: 010052e1 cmp      r2, r1
00168DD8: 0500000a beq      #0x168df4
00168DDC: 100090e5 ldr      r0, [r0, #0x10]
00168DE0: 000050e3 cmp      r0, #0
00168DE4: 0700000a beq      #0x168e08
00168DE8: 042090e5 ldr      r2, [r0, #4]
00168DEC: 010052e1 cmp      r2, r1
00168DF0: f9ffff1a bne      #0x168ddc
00168DF4: 000056e3 cmp      r6, #0
00168DF8: 0200000a beq      #0x168e08
00168DFC: 540001e3 movw     r0, #0x1054
00168E00: 0060d6e7 ldrb     r6, [r6, r0]
00168E04: 000000ea b        #0x168e0c
00168E08: ff60a0e3 mov      r6, #0xff
00168E0C: 0760c5e5 strb     r6, [r5, #7]
00168E10: 1000d5e5 ldrb     r0, [r5, #0x10]
00168E14: 010050e3 cmp      r0, #1
00168E18: 1a00001a bne      #0x168e88
00168E1C: 20070be3 movw     r0, #0xb720
00168E20: 0000d4e7 ldrb     r0, [r4, r0]
00168E24: 000050e3 cmp      r0, #0
00168E28: 1600000a beq      #0x168e88
00168E2C: f813d5e1 ldrsh    r1, [r5, #0x38]
00168E30: 2c070be3 movw     r0, #0xb72c
00168E34: 000084e0 add      r0, r4, r0
00168E38: 000a90ed vldr     s0, [r0]
00168E3C: 30070be3 movw     r0, #0xb730
00168E40: 000084e0 add      r0, r4, r0
00168E44: 101a01ee vmov     s2, r1
00168E48: c11ab8ee vcvt.f32.s32 s2, s2
00168E4C: 010a20ee vmul.f32 s0, s0, s2
00168E50: c00abdee vcvt.s32.f32 s0, s0
00168E54: 001a90ed vldr     s2, [r0]
00168E58: 100a10ee vmov     r0, s0
00168E5C: b803c5e1 strh     r0, [r5, #0x38]
00168E60: 3c00d5e5 ldrb     r0, [r5, #0x3c]
00168E64: 100a00ee vmov     s0, r0
00168E68: 400ab8ee vcvt.f32.u32 s0, s0
00168E6C: 000a31ee vadd.f32 s0, s2, s0
00168E70: c00abcee vcvt.u32.f32 s0, s0
00168E74: 100a10ee vmov     r0, s0
00168E78: 3c00c5e5 strb     r0, [r5, #0x3c]
00168E7C: 34070be3 movw     r0, #0xb734
00168E80: f00094e1 ldrsh    r0, [r4, r0]
00168E84: a00085e5 str      r0, [r5, #0xa0]
00168E88: 04d08de2 add      sp, sp, #4
00168E8C: f08fbde8 pop      {r4, r5, r6, r7, r8, sb, sl, fp, pc}