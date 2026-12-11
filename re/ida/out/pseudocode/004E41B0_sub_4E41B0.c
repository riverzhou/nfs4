int __userpurge sub_4E41B0@<eax>(int result@<eax>, int a2, int a3, float a4)
{
  char v4; // bl
  float *v7; // eax
  float *v9; // eax
  int v11; // eax
  int v12; // eax
  char v13; // bl
  int v14; // eax
  float *v15; // eax
  float *v17; // eax
  int v19; // eax
  int v20; // eax
  char v21; // bl
  int v22; // eax
  float *v23; // eax
  float *v25; // eax
  int v27; // eax
  int v28; // eax
  char v29; // bl
  int v30; // eax
  float *v31; // eax
  float *v33; // eax
  int v35; // eax
  int v36; // eax
  char v37; // bl
  int v38; // eax
  int v39; // eax
  float *v40; // eax
  float *v42; // eax
  int v44; // eax
  int v45; // eax
  char v46; // bl
  int v47; // eax
  float *v48; // eax
  float *v50; // eax
  int v52; // eax
  int v53; // eax
  char v54; // bl
  int v55; // eax
  float *v56; // eax
  float *v58; // eax
  int v60; // eax
  int v61; // eax
  char v62; // bl
  int v63; // eax
  float *v64; // eax
  float *v66; // eax
  int v68; // eax
  int v69; // eax
  char v70; // bl
  int v71; // eax
  unsigned __int8 v73; // ch
  float v77; // [esp+0h] [ebp-32h]
  float v78; // [esp+0h] [ebp-32h]
  float v79; // [esp+0h] [ebp-32h]
  float v80; // [esp+0h] [ebp-32h]
  float v81; // [esp+0h] [ebp-32h]
  float v82; // [esp+0h] [ebp-32h]
  float v83; // [esp+0h] [ebp-32h]
  float v84; // [esp+0h] [ebp-32h]
  int v85; // [esp+0h] [ebp-32h]
  int v86; // [esp+4h] [ebp-2Eh]
  int v87; // [esp+8h] [ebp-2Ah]
  int v92; // [esp+34h] [ebp+2h]
  unsigned int v93; // [esp+34h] [ebp+2h]
  int v94; // [esp+38h] [ebp+6h]
  int v95; // [esp+3Ch] [ebp+Ah]
  int v96; // [esp+40h] [ebp+Eh]
  int v97; // [esp+44h] [ebp+12h] BYREF
  int v98; // [esp+48h] [ebp+16h]
  int v99; // [esp+4Ch] [ebp+1Ah]
  int v100; // [esp+50h] [ebp+1Eh]
  int v107; // [esp+6Ch] [ebp+3Ah]
  unsigned int v109; // [esp+74h] [ebp+42h]
  int i; // [esp+78h] [ebp+46h]
  int v111; // [esp+7Ch] [ebp+4Ah]
  float *v112; // [esp+80h] [ebp+4Eh]
  float *v113; // [esp+84h] [ebp+52h]
  float *v114; // [esp+88h] [ebp+56h]
  float *v115; // [esp+8Ch] [ebp+5Ah]
  float *v117; // [esp+94h] [ebp+62h]
  float *v118; // [esp+98h] [ebp+66h]
  float *v119; // [esp+9Ch] [ebp+6Ah]
  float *v120; // [esp+A0h] [ebp+6Eh]
  int v121; // [esp+A4h] [ebp+72h]

  v92 = result;
  v107 = 0;
  v98 = 0;
  v111 = 5;
  if ( dword_7C4BEC != 1 && dword_660F70 == 0 )
  {
    result = dword_687BBC;
    if ( dword_687BBC != 0 )
    {
      result = BYTE2(dword_687BBC);
      if ( BYTE2(dword_687BBC) >= 0xE0u )
      {
        result = BYTE1(dword_687BBC);
        if ( BYTE1(dword_687BBC) >= 0xE0u )
        {
          result = (unsigned __int8)dword_687BBC;
          if ( (unsigned __int8)dword_687BBC >= 0xC8u )
          {
            sub_51A030(&v97);
            v121 = v96;
            __asm
            {
              fld     dbl_59A00F
              fild    [ebp+76h+var_4]
              fmul    st, st(1)
              fstp    [ebp+76h+var_44]
            }
            v121 = v97;
            __asm
            {
              fild    [ebp+76h+var_4]
              fmulp   st(1), st
              fstp    [ebp+76h+var_40]
            }
            v86 = a2;
            v87 = a3;
            result = 1065352960;
            if ( dword_680F94 <= 1065352960 )
            {
              v4 = 16;
            }
            else
            {
              v4 = 0;
              if ( a3 < 0 || a3 < dword_680F80 )
              {
                v4 = 8;
              }
              else if ( a3 > dword_680F84 )
              {
                v4 = 4;
              }
              result = a2;
              if ( a2 < 0 || a2 < dword_680F78 )
              {
                v4 |= 1u;
              }
              else if ( a2 > dword_680F7C )
              {
                v4 |= 2u;
              }
            }
            if ( v4 == 0 )
            {
              v93 = v92 | 0xFF000000;
              __asm
              {
                fld     [ebp+76h+arg_4]
                fsub    [ebp+76h+var_40]
                fld     [ebp+76h+arg_0]
                fsub    [ebp+76h+var_44]
                fmul    st, st
                fxch    st(1)
                fmul    st, st
                fadd    st, st(1)
                fsqrt
                ffree   st(1)
                fstp    [ebp+76h+var_4]
                fld     [ebp+76h+var_40]
                fld     [ebp+76h+var_44]
                fmul    st, st
                fxch    st(1)
                fmul    st, st
                fadd    st, st(1)
                fsqrt
                ffree   st(1)
                fdivr   [ebp+76h+var_4]
                fstp    [ebp+76h+var_38]
                fld     [ebp+76h+arg_4]
                fsub    [ebp+76h+var_40]
                fdiv    [ebp+76h+var_40]
                fld     [ebp+76h+arg_0]
                fsub    [ebp+76h+var_44]
                fdiv    [ebp+76h+var_44]
                faddp   st(1), st
                fmul    dbl_59A00F
                fstp    [ebp+76h+var_48]
                fld1
                fld     flt_59A017
                fld     [ebp+76h+var_38]
                fcom    st(1)
                fnstsw  ax
              }
              if ( (_AX & 0x100) != 0 )
              {
                __asm { fxch    st(1) }
              }
              else
              {
                __asm
                {
                  fcom    st(2)
                  fnstsw  ax
                }
                if ( (_AX & 0x100) == 0 && (_AX & 0x4000) == 0 )
                  __asm { fxch    st(2) }
              }
              __asm
              {
                ffree   st(1)
                ffree   st(2)
                fstp    [ebp+76h+var_48]
                fld     [ebp+76h+var_48]
                fmul    flt_59A01B
                fstp    [ebp+76h+var_48]
              }
              v107 = dword_828FD8;
              dword_828FD8 += 223;
              LOBYTE(dword_828FD8) = dword_828FD8 & 0xE0;
              if ( dword_828FD8 - dword_828FD0 <= dword_828FD4 )
              {
                v112 = (float *)(v107 + 64);
                v113 = (float *)(v107 + 96);
                v114 = (float *)(v107 + 128);
                v115 = (float *)(v107 + 160);
                __asm
                {
                  fld     [ebp+76h+arg_8]
                  fmul    flt_59A01F
                  fstp    [ebp+76h+var_54]
                }
                v99 = a2;
                v100 = a3;
                *(_WORD *)(v107 + 4) = 0;
                *(_DWORD *)v107 = v98;
                *(_WORD *)(v107 + 6) = 129;
                *(_DWORD *)(v107 + 24) = &unk_8AA3A0;
                *(_DWORD *)(v107 + 8) = v112;
                *(_DWORD *)(v107 + 12) = v113;
                *(_DWORD *)(v107 + 16) = v114;
                *(_DWORD *)(v107 + 20) = v115;
                __asm { fld     [ebp+76h+var_48] }
                __asm { fstp    [esp+0A8h+var_A8]; float }
                sub_5471C0(v77);
                __asm
                {
                  fmul    [ebp+76h+var_54]
                  fmul    flt_5B0950
                }
                v7 = v112;
                __asm
                {
                  fsubr   [ebp+76h+var_5C]
                  fstp    dword ptr [eax]
                }
                *v7 = _ET1;
                __asm { fld     [ebp+76h+var_48] }
                __asm { fstp    [esp+0A8h+var_A8]; float }
                sub_5471E0(v78);
                __asm
                {
                  fmul    [ebp+76h+var_54]
                  fmul    flt_5B0954
                }
                v9 = v112;
                __asm
                {
                  fsubr   [ebp+76h+var_58]
                  fstp    dword ptr [eax+4]
                }
                v9[1] = _ET1;
                v112[2] = 1.0;
                v112[3] = 0.99998474;
                v112[5] = 0.0;
                *((_DWORD *)v112 + 4) = v93;
                v11 = *((_DWORD *)v112 + 3);
                if ( v11 < 0 || v11 >= dword_680F94 )
                {
                  v13 = 16;
                }
                else
                {
                  v12 = *((_DWORD *)v112 + 1);
                  v13 = 0;
                  if ( v12 < 0 || v12 < dword_680F80 )
                  {
                    v13 = 8;
                  }
                  else if ( v12 > dword_680F84 )
                  {
                    v13 = 4;
                  }
                  v14 = *(_DWORD *)v112;
                  if ( *(int *)v112 < 0 || v14 < dword_680F78 )
                  {
                    v13 |= 1u;
                  }
                  else if ( v14 > dword_680F7C )
                  {
                    v13 |= 2u;
                  }
                }
                *((_BYTE *)v112 + 20) = v13;
                __asm { fld     [ebp+76h+var_48] }
                __asm { fstp    [esp+0A8h+var_A8]; float }
                sub_5471E0(v79);
                __asm
                {
                  fmul    [ebp+76h+var_54]
                  fmul    flt_5B0950
                }
                v15 = v113;
                __asm
                {
                  fadd    [ebp+76h+var_5C]
                  fstp    dword ptr [eax]
                }
                *v15 = _ET1;
                __asm { fld     [ebp+76h+var_48] }
                __asm { fstp    [esp+0A8h+var_A8]; float }
                sub_5471C0(v80);
                __asm
                {
                  fmul    [ebp+76h+var_54]
                  fmul    flt_5B0954
                }
                v17 = v113;
                __asm
                {
                  fsubr   [ebp+76h+var_58]
                  fstp    dword ptr [eax+4]
                }
                v17[1] = _ET1;
                v113[2] = 1.0;
                v113[3] = 0.99998474;
                v113[5] = 0.0;
                *((_DWORD *)v113 + 4) = v93;
                v19 = *((_DWORD *)v113 + 3);
                if ( v19 < 0 || v19 >= dword_680F94 )
                {
                  v21 = 16;
                }
                else
                {
                  v20 = *((_DWORD *)v113 + 1);
                  v21 = 0;
                  if ( v20 < 0 || v20 < dword_680F80 )
                  {
                    v21 = 8;
                  }
                  else if ( v20 > dword_680F84 )
                  {
                    v21 = 4;
                  }
                  v22 = *(_DWORD *)v113;
                  if ( *(int *)v113 < 0 || v22 < dword_680F78 )
                  {
                    v21 |= 1u;
                  }
                  else if ( v22 > dword_680F7C )
                  {
                    v21 |= 2u;
                  }
                }
                *((_BYTE *)v113 + 20) = v21;
                __asm { fld     [ebp+76h+var_48] }
                __asm { fstp    [esp+0A8h+var_A8]; float }
                sub_5471C0(v81);
                __asm
                {
                  fmul    [ebp+76h+var_54]
                  fmul    flt_5B0950
                }
                v23 = v114;
                __asm
                {
                  fadd    [ebp+76h+var_5C]
                  fstp    dword ptr [eax]
                }
                *v23 = _ET1;
                __asm { fld     [ebp+76h+var_48] }
                __asm { fstp    [esp+0A8h+var_A8]; float }
                sub_5471E0(v82);
                __asm
                {
                  fmul    [ebp+76h+var_54]
                  fmul    flt_5B0954
                }
                v25 = v114;
                __asm
                {
                  fadd    [ebp+76h+var_58]
                  fstp    dword ptr [eax+4]
                }
                v25[1] = _ET1;
                v114[2] = 1.0;
                v114[3] = 0.99998474;
                v114[5] = 0.0;
                *((_DWORD *)v114 + 4) = v93;
                v27 = *((_DWORD *)v114 + 3);
                if ( v27 < 0 || v27 >= dword_680F94 )
                {
                  v29 = 16;
                }
                else
                {
                  v28 = *((_DWORD *)v114 + 1);
                  v29 = 0;
                  if ( v28 < 0 || v28 < dword_680F80 )
                  {
                    v29 = 8;
                  }
                  else if ( v28 > dword_680F84 )
                  {
                    v29 = 4;
                  }
                  v30 = *(_DWORD *)v114;
                  if ( *(int *)v114 < 0 || v30 < dword_680F78 )
                  {
                    v29 |= 1u;
                  }
                  else if ( v30 > dword_680F7C )
                  {
                    v29 |= 2u;
                  }
                }
                *((_BYTE *)v114 + 20) = v29;
                __asm { fld     [ebp+76h+var_48] }
                __asm { fstp    [esp+0A8h+var_A8]; float }
                sub_5471E0(v83);
                __asm
                {
                  fmul    [ebp+76h+var_54]
                  fmul    flt_5B0950
                }
                v31 = v115;
                __asm
                {
                  fsubr   [ebp+76h+var_5C]
                  fstp    dword ptr [eax]
                }
                *v31 = _ET1;
                __asm { fld     [ebp+76h+var_48] }
                __asm { fstp    [esp+0A8h+var_A8]; float }
                sub_5471C0(v84);
                __asm
                {
                  fmul    [ebp+76h+var_54]
                  fmul    flt_5B0954
                }
                v33 = v115;
                __asm
                {
                  fadd    [ebp+76h+var_58]
                  fstp    dword ptr [eax+4]
                }
                v33[1] = _ET1;
                v115[2] = 1.0;
                v115[3] = 0.99998474;
                v115[5] = 0.0;
                *((_DWORD *)v115 + 4) = v93;
                v35 = *((_DWORD *)v115 + 3);
                if ( v35 < 0 || v35 >= dword_680F94 )
                {
                  v37 = 16;
                }
                else
                {
                  v36 = *((_DWORD *)v115 + 1);
                  v37 = 0;
                  if ( v36 < 0 || v36 < dword_680F80 )
                  {
                    v37 = 8;
                  }
                  else if ( v36 > dword_680F84 )
                  {
                    v37 = 4;
                  }
                  v38 = *(_DWORD *)v115;
                  if ( *(int *)v115 < 0 || v38 < dword_680F78 )
                  {
                    v37 |= 1u;
                  }
                  else if ( v38 > dword_680F7C )
                  {
                    v37 |= 2u;
                  }
                }
                *((_BYTE *)v115 + 20) = v37;
                *(_DWORD *)(v107 + 28) = 0;
                v98 = v107;
              }
              else
              {
                sub_4010E0(aRenderGettmRam_2);
              }
              if ( dword_661958 != 0 )
              {
                v39 = *(_DWORD *)dword_661958;
              }
              else if ( dword_661950 != 0 )
              {
                v39 = *(_DWORD *)dword_661950;
              }
              else
              {
                v39 = 0;
              }
              if ( v39 != 1 || dword_7CBACC == 0 || dword_7CBAD4 == 0 )
              {
                v121 = v94 + v96 / 2;
                __asm
                {
                  fild    [ebp+76h+var_4]
                  fstp    [ebp+76h+var_7C]
                }
                v121 = v95 + v97 / 2;
                __asm
                {
                  fild    [ebp+76h+var_4]
                  fstp    [ebp+76h+var_78]
                  fld     [ebp+76h+var_7C]
                  fsub    [ebp+76h+var_A4]
                  fadd    [ebp+76h+var_7C]
                  fstp    [ebp+76h+var_84]
                  fld     [ebp+76h+var_78]
                  fsub    [ebp+76h+var_A0]
                  fadd    [ebp+76h+var_78]
                  fstp    [ebp+76h+var_80]
                  fld     [ebp+76h+var_84]
                  fsub    [ebp+76h+var_A4]
                  fstp    [ebp+76h+var_50]
                  fld     [ebp+76h+var_80]
                  fsub    [ebp+76h+var_A0]
                  fstp    [ebp+76h+var_4C]
                }
                for ( i = 0; i < 20; ++i )
                {
                  _EAX = i;
                  __asm
                  {
                    fld1
                    fsub    [ebp+76h+var_38]
                    fmul    flt_5BCE98[eax*4]
                    fld1
                    fsubrp  st(1), st
                    fstp    [ebp+76h+var_18]
                    fld     [ebp+76h+var_18]
                    fmul    flt_59A023
                  }
                  __asm { fistp   [esp+0A8h+var_A8] }
                  v73 = BYTE1(v85);
                  if ( v85 >= 0x10000 )
                    v73 = -1;
                  v109 = ((v73 * (v93 & 0xFF00FF)) >> 8) & 0xFF00FF | (v73 * ((v93 & 0xFF00FF00) >> 8)) & 0xFF00FF00;
                  _EAX = i;
                  __asm
                  {
                    fld     [ebp+76h+var_50]
                    fmul    flt_5BCDF8[eax*4]
                    fadd    [ebp+76h+var_A4]
                    fstp    [ebp+76h+var_5C]
                  }
                  _EAX = i;
                  __asm
                  {
                    fld     [ebp+76h+var_4C]
                    fmul    flt_5BCDF8[eax*4]
                    fadd    [ebp+76h+var_A0]
                    fstp    [ebp+76h+var_58]
                  }
                  _EAX = i;
                  __asm
                  {
                    fld     [ebp+76h+arg_8]
                    fmul    flt_5BCE48[eax*4]
                    fld     [ebp+76h+var_38]
                    fmul    flt_59A027
                    fld1
                    fsubrp  st(1), st
                    fmulp   st(1), st
                    fstp    [ebp+76h+var_54]
                  }
                  v107 = dword_828FD8;
                  dword_828FD8 += 223;
                  LOBYTE(dword_828FD8) = dword_828FD8 & 0xE0;
                  if ( dword_828FD8 - dword_828FD0 > dword_828FD4 )
                    return sub_4010E0(aRenderGettmRam_2);
                  v117 = (float *)(v107 + 64);
                  v118 = (float *)(v107 + 96);
                  v119 = (float *)(v107 + 128);
                  v120 = (float *)(v107 + 160);
                  *(_WORD *)(v107 + 4) = 0;
                  *(_DWORD *)v107 = v98;
                  *(_WORD *)(v107 + 6) = 129;
                  *(_DWORD *)(v107 + 24) = &unk_8AA3F4;
                  *(_DWORD *)(v107 + 8) = v117;
                  *(_DWORD *)(v107 + 12) = v118;
                  *(_DWORD *)(v107 + 16) = v119;
                  *(_DWORD *)(v107 + 20) = v120;
                  __asm
                  {
                    fld     [ebp+76h+var_54]
                    fmul    flt_5B0950
                  }
                  v40 = v117;
                  __asm
                  {
                    fsubr   [ebp+76h+var_5C]
                    fstp    dword ptr [eax]
                  }
                  *v40 = _ET1;
                  __asm
                  {
                    fld     [ebp+76h+var_54]
                    fmul    flt_5B0954
                  }
                  v42 = v117;
                  __asm
                  {
                    fsubr   [ebp+76h+var_58]
                    fstp    dword ptr [eax+4]
                  }
                  v42[1] = _ET1;
                  v117[2] = 1.0;
                  v117[3] = 0.99998474;
                  v117[5] = 0.0;
                  *((_DWORD *)v117 + 4) = v109;
                  v44 = *((_DWORD *)v117 + 3);
                  if ( v44 < 0 || v44 >= dword_680F94 )
                  {
                    v46 = 16;
                  }
                  else
                  {
                    v45 = *((_DWORD *)v117 + 1);
                    v46 = 0;
                    if ( v45 < 0 || v45 < dword_680F80 )
                    {
                      v46 = 8;
                    }
                    else if ( v45 > dword_680F84 )
                    {
                      v46 = 4;
                    }
                    v47 = *(_DWORD *)v117;
                    if ( *(int *)v117 < 0 || v47 < dword_680F78 )
                    {
                      v46 |= 1u;
                    }
                    else if ( v47 > dword_680F7C )
                    {
                      v46 |= 2u;
                    }
                  }
                  *((_BYTE *)v117 + 20) = v46;
                  __asm
                  {
                    fld     [ebp+76h+var_54]
                    fmul    flt_5B0950
                  }
                  v48 = v118;
                  __asm
                  {
                    fadd    [ebp+76h+var_5C]
                    fstp    dword ptr [eax]
                  }
                  *v48 = _ET1;
                  __asm
                  {
                    fld     [ebp+76h+var_54]
                    fmul    flt_5B0954
                  }
                  v50 = v118;
                  __asm
                  {
                    fsubr   [ebp+76h+var_58]
                    fstp    dword ptr [eax+4]
                  }
                  v50[1] = _ET1;
                  v118[2] = 1.0;
                  v118[3] = 0.99998474;
                  v118[5] = 0.0;
                  *((_DWORD *)v118 + 4) = v109;
                  v52 = *((_DWORD *)v118 + 3);
                  if ( v52 < 0 || v52 >= dword_680F94 )
                  {
                    v54 = 16;
                  }
                  else
                  {
                    v53 = *((_DWORD *)v118 + 1);
                    v54 = 0;
                    if ( v53 < 0 || v53 < dword_680F80 )
                    {
                      v54 = 8;
                    }
                    else if ( v53 > dword_680F84 )
                    {
                      v54 = 4;
                    }
                    v55 = *(_DWORD *)v118;
                    if ( *(int *)v118 < 0 || v55 < dword_680F78 )
                    {
                      v54 |= 1u;
                    }
                    else if ( v55 > dword_680F7C )
                    {
                      v54 |= 2u;
                    }
                  }
                  *((_BYTE *)v118 + 20) = v54;
                  __asm
                  {
                    fld     [ebp+76h+var_54]
                    fmul    flt_5B0950
                  }
                  v56 = v119;
                  __asm
                  {
                    fadd    [ebp+76h+var_5C]
                    fstp    dword ptr [eax]
                  }
                  *v56 = _ET1;
                  __asm
                  {
                    fld     [ebp+76h+var_54]
                    fmul    flt_5B0954
                  }
                  v58 = v119;
                  __asm
                  {
                    fadd    [ebp+76h+var_58]
                    fstp    dword ptr [eax+4]
                  }
                  v58[1] = _ET1;
                  v119[2] = 1.0;
                  v119[3] = 0.99998474;
                  v119[5] = 0.0;
                  *((_DWORD *)v119 + 4) = v109;
                  v60 = *((_DWORD *)v119 + 3);
                  if ( v60 < 0 || v60 >= dword_680F94 )
                  {
                    v62 = 16;
                  }
                  else
                  {
                    v61 = *((_DWORD *)v119 + 1);
                    v62 = 0;
                    if ( v61 < 0 || v61 < dword_680F80 )
                    {
                      v62 = 8;
                    }
                    else if ( v61 > dword_680F84 )
                    {
                      v62 = 4;
                    }
                    v63 = *(_DWORD *)v119;
                    if ( *(int *)v119 < 0 || v63 < dword_680F78 )
                    {
                      v62 |= 1u;
                    }
                    else if ( v63 > dword_680F7C )
                    {
                      v62 |= 2u;
                    }
                  }
                  *((_BYTE *)v119 + 20) = v62;
                  __asm
                  {
                    fld     [ebp+76h+var_54]
                    fmul    flt_5B0950
                  }
                  v64 = v120;
                  __asm
                  {
                    fsubr   [ebp+76h+var_5C]
                    fstp    dword ptr [eax]
                  }
                  *v64 = _ET1;
                  __asm
                  {
                    fld     [ebp+76h+var_54]
                    fmul    flt_5B0954
                  }
                  v66 = v120;
                  __asm
                  {
                    fadd    [ebp+76h+var_58]
                    fstp    dword ptr [eax+4]
                  }
                  v66[1] = _ET1;
                  v120[2] = 1.0;
                  v120[3] = 0.99998474;
                  v120[5] = 0.0;
                  *((_DWORD *)v120 + 4) = v109;
                  v68 = *((_DWORD *)v120 + 3);
                  if ( v68 < 0 || v68 >= dword_680F94 )
                  {
                    v70 = 16;
                  }
                  else
                  {
                    v69 = *((_DWORD *)v120 + 1);
                    v70 = 0;
                    if ( v69 < 0 || v69 < dword_680F80 )
                    {
                      v70 = 8;
                    }
                    else if ( v69 > dword_680F84 )
                    {
                      v70 = 4;
                    }
                    v71 = *(_DWORD *)v120;
                    if ( *(int *)v120 < 0 || v71 < dword_680F78 )
                    {
                      v70 |= 1u;
                    }
                    else if ( v71 > dword_680F7C )
                    {
                      v70 |= 2u;
                    }
                  }
                  *((_BYTE *)v120 + 20) = v70;
                  *(_DWORD *)(v107 + 28) = 0;
                  v98 = v107;
                }
              }
              return sub_523340(0.0);
            }
          }
        }
      }
    }
  }
  return result;
}
