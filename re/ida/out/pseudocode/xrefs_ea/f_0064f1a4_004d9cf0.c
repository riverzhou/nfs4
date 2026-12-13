__int16 __usercall sub_4D9CF0@<ax>(int a1@<eax>, int a2@<edx>, int a3@<ecx>, int a4@<ebx>)
{
  float *v5; // ecx
  __int16 result; // ax
  int v14; // ecx
  int v15; // ecx
  int v16; // ecx
  int v17; // ecx
  int v18; // ecx
  int v19; // ecx
  int v20; // eax
  int v21; // edx
  float *v22; // ebx
  float *v24; // ecx
  float *v33; // ecx
  float *v39; // ebx
  float *v41; // ecx
  float *v50; // ecx
  int v56; // edx
  int v57; // eax
  _DWORD *v58; // esi
  int v66; // [esp+0h] [ebp-C6h]
  int v67; // [esp+4h] [ebp-C2h]
  float v68; // [esp+8h] [ebp-BEh]
  float v69; // [esp+Ch] [ebp-BAh]
  float v70; // [esp+10h] [ebp-B6h]
  float v71; // [esp+10h] [ebp-B6h]
  float v72; // [esp+14h] [ebp-B2h]
  int v73; // [esp+14h] [ebp-B2h]
  int v74; // [esp+14h] [ebp-B2h]
  float v75; // [esp+14h] [ebp-B2h]
  float v76; // [esp+14h] [ebp-B2h]
  int v77; // [esp+18h] [ebp-AEh] BYREF
  int v78; // [esp+1Ch] [ebp-AAh]
  int v81[3]; // [esp+28h] [ebp-9Eh] BYREF
  _DWORD v82[3]; // [esp+34h] [ebp-92h] BYREF
  _DWORD v83[3]; // [esp+40h] [ebp-86h] BYREF
  int v84; // [esp+4Ch] [ebp-7Ah] BYREF
  int v85; // [esp+50h] [ebp-76h]
  int v86; // [esp+54h] [ebp-72h]
  int v90; // [esp+64h] [ebp-62h]
  int v91; // [esp+68h] [ebp-5Eh]
  int v92; // [esp+6Ch] [ebp-5Ah]
  int v93; // [esp+70h] [ebp-56h]
  int v94; // [esp+74h] [ebp-52h]
  int v95; // [esp+78h] [ebp-4Eh]
  int v96; // [esp+7Ch] [ebp-4Ah]
  int v97; // [esp+80h] [ebp-46h]
  int v98; // [esp+84h] [ebp-42h]
  int v99; // [esp+88h] [ebp-3Eh]
  int v100; // [esp+8Ch] [ebp-3Ah]
  int v101; // [esp+90h] [ebp-36h]
  int v102; // [esp+98h] [ebp-2Eh] BYREF
  int v103; // [esp+9Ch] [ebp-2Ah]
  int v104; // [esp+A0h] [ebp-26h]
  int v106; // [esp+A8h] [ebp-1Eh]
  int v107; // [esp+ACh] [ebp-1Ah]
  int v108; // [esp+B0h] [ebp-16h]
  int v109; // [esp+B4h] [ebp-12h]
  int v110; // [esp+B8h] [ebp-Eh]
  int v111; // [esp+BCh] [ebp-Ah]
  int v114; // [esp+C8h] [ebp+2h]
  int v115; // [esp+CCh] [ebp+6h]
  int v116; // [esp+D0h] [ebp+Ah]
  float v117; // [esp+D4h] [ebp+Eh]
  int v118; // [esp+D8h] [ebp+12h]
  int v119; // [esp+DCh] [ebp+16h]
  int v120; // [esp+E0h] [ebp+1Ah]
  int v121; // [esp+E4h] [ebp+1Eh] BYREF
  int v122; // [esp+E8h] [ebp+22h]
  int v123; // [esp+ECh] [ebp+26h]
  int v124; // [esp+F0h] [ebp+2Ah]
  int v128; // [esp+100h] [ebp+3Ah]
  int v129; // [esp+104h] [ebp+3Eh]
  int v131; // [esp+10Ch] [ebp+46h]
  int v132; // [esp+110h] [ebp+4Ah]
  int v133; // [esp+114h] [ebp+4Eh]
  int v135; // [esp+11Ch] [ebp+56h]
  float v136; // [esp+120h] [ebp+5Ah]
  float v137; // [esp+124h] [ebp+5Eh]
  int v139; // [esp+12Ch] [ebp+66h]
  BOOL v140; // [esp+130h] [ebp+6Ah]
  char *v141; // [esp+134h] [ebp+6Eh]
  int v143; // [esp+13Ch] [ebp+76h]
  float v144; // [esp+140h] [ebp+7Ah]
  int v145; // [esp+144h] [ebp+7Eh]

  v132 = a1;
  v120 = a2;
  v115 = a4;
  v123 = a3;
  v117 = 1.0;
  if ( dword_7C4CF4 != 0 )
    v143 = -1082130432;
  else
    v143 = 1065353216;
  v139 = v143;
  v141 = sub_4CEE80(v132);
  sub_51A080(&v121, &v102);
  v133 = *((_DWORD *)v141 + 1);
  v140 = dword_7C4BEC == 1;
  sub_4CEED0(14, v133, &v77);
  v109 = v78;
  v124 = v77;
  __asm
  {
    fld     [ebp+82h+var_128]
    fsub    [ebp+82h+var_130]
    fstp    [ebp+82h+var_50]
    fld     [ebp+82h+var_124]
    fsub    [ebp+82h+var_12C]
    fstp    [ebp+82h+var_54]
  }
  if ( v140 && v132 == 1 )
  {
    __asm
    {
      fild    ds:dword_853A9C
      fmul    flt_599B57
      fadd    [ebp+82h+var_58]
      fstp    [ebp+82h+var_58]
    }
  }
  __asm
  {
    fld     ds:flt_7CB080
    fmul    flt_599B5B
    fstp    [ebp+82h+var_10]
    fld     [ebp+82h+var_50]
    fadd    [ebp+82h+var_10]
  }
  __asm { fstp    [ebp+82h+var_8] }
  if ( dword_7CB0B8 != 0 )
  {
    v69 = v144;
    __asm { fld     [ebp+82h+var_54] }
    __asm
    {
      fstp    [esp+140h+var_140]; float
      fld     [ebp+82h+var_58]
      fsub    ds:flt_7CB080
    }
    __asm
    {
      fstp    [esp+144h+var_144]; float
      fld     [ebp+82h+var_94]
    }
  }
  else
  {
    __asm
    {
      fld     ds:flt_7CB088
      fld     st
    }
    __asm { fmul    flt_599B5B }
    v69 = v144;
    __asm { fadd    [ebp+82h+var_54] }
    __asm
    {
      fstp    [esp+140h+var_140]
      fld     [ebp+82h+var_58]
      fsub    ds:flt_7CB080
    }
    __asm
    {
      fstp    [esp+144h+var_144]
      fsubr   [ebp+82h+var_94]
    }
  }
  __asm { fstp    [esp+148h+var_148]; float }
  sub_4D2960(v66, v67, v68, v69, 0, 0);
  _EBX = v120 + 8;
  v5 = (float *)v81;
  _EAX = v115 + 8;
  __asm
  {
    fld     dword ptr [eax]
    fsub    dword ptr [ebx]
    fld     dword ptr [eax+4]
    fsub    dword ptr [ebx+4]
    fld     dword ptr [eax+8]
    fsub    dword ptr [ebx+8]
    fstp    dword ptr [ecx+8]
  }
  v5[2] = _ET1;
  __asm { fstp    dword ptr [ecx+4] }
  v5[1] = _ET1;
  __asm { fstp    dword ptr [ecx] }
  *v5 = _ET1;
  sub_5470C0();
  __asm { fstp    [ebp+82h+var_88] }
  sub_5470C0();
  __asm
  {
    fstp    [ebp+82h+var_4C]
    fld     [ebp+82h+var_88]
    fabs
    fcomp   dbl_599B63
    fnstsw  ax
  }
  if ( (result & 0x100) != 0 || (result & 0x4000) != 0 )
  {
    __asm
    {
      fld     [ebp+82h+var_4C]
      fabs
      fcomp   dbl_599B63
      fnstsw  ax
    }
    if ( (result & 0x100) != 0 || (result & 0x4000) != 0 )
    {
      __asm
      {
        fld     [ebp+82h+var_88]
        fmul    st, st
        fld     [ebp+82h+var_4C]
        fmul    st, st
        faddp   st(1), st
      }
      __asm { fstp    [esp+134h+var_134]; float }
      sub_5471B0(v72);
      __asm
      {
        fstp    [ebp+82h+var_30]
        fld     [ebp+82h+var_30]
        fmul    flt_599B5B
        fmul    dbl_599B6B
        fld1
        fcom    st(1)
        fnstsw  ax
      }
      if ( (_AX & 0x100) == 0 && (_AX & 0x4000) == 0 )
        __asm { fxch    st(1) }
      __asm
      {
        ffree   st(1)
        fld1
        fsubrp  st(1), st
        fstp    [ebp+82h+var_74]
        fld     flt_599B73
        fld     st
        fld1
        fld     [ebp+82h+var_74]
        fmulp   st(3), st
        fxch    st(1)
        fxch    st(2)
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
        fstp    [ebp+82h+var_74]
      }
      v90 = v109;
      v91 = v124;
      __asm
      {
        fld     [ebp+82h+var_94]
        fadd    [ebp+82h+var_54]
        fstp    [ebp+82h+var_DC]
      }
      v93 = v124;
      __asm
      {
        fld     [ebp+82h+var_94]
        fadd    [ebp+82h+var_54]
        fstp    [ebp+82h+var_D4]
        fld     [ebp+82h+var_58]
        fadd    [ebp+82h+var_50]
        fstp    [ebp+82h+var_D0]
      }
      v96 = v109;
      __asm
      {
        fld     [ebp+82h+var_58]
        fadd    [ebp+82h+var_50]
        fstp    [ebp+82h+var_C8]
      }
      v98 = v92;
      v99 = v124;
      v100 = v109;
      v101 = v124;
      sub_4DA810(v109, v124, v92, v124, v94, v95, v109, v97, 1, v123);
      __asm { fld     [ebp+82h+var_50] }
      _CHP(v14);
      __asm
      {
        fistp   [ebp+82h+var_4]
        fld     [ebp+82h+var_54]
      }
      _CHP(v15);
      __asm
      {
        fistp   [ebp+82h+var_A4]
        fld     [ebp+82h+var_58]
      }
      _CHP(v16);
      __asm
      {
        fistp   [ebp+82h+var_A0]
        fld     [ebp+82h+var_94]
      }
      _CHP(v17);
      v18 = v145;
      __asm { fistp   [ebp+82h+var_4] }
      sub_51A120(v18, v106);
      sub_469170(0x68u, 1);
      v90 = v109;
      v91 = v124;
      __asm
      {
        fld     [ebp+82h+var_94]
        fadd    [ebp+82h+var_54]
        fstp    [ebp+82h+var_DC]
      }
      v93 = v124;
      __asm
      {
        fld     flt_599B57
        fld     [ebp+82h+var_54]
        fmul    st, st(1)
        fadd    [ebp+82h+var_94]
        fstp    [ebp+82h+var_D4]
        fmul    [ebp+82h+var_50]
        fadd    [ebp+82h+var_58]
        fstp    [ebp+82h+var_D0]
      }
      v100 = v92;
      v101 = v124;
      v98 = v109;
      v99 = v124;
      sub_4DAAE0(v109, v124, v92, v124, v94, v95, 1, 788561664);
      v20 = *(_DWORD *)(v120 + 248) - 200;
      if ( v20 < 0 )
        v20 += dword_65A9D0;
      v107 = v20;
      __asm { fld     flt_599B73 }
      __asm { fistp   [esp+134h+var_134] }
      __asm { fld     [ebp+82h+var_74] }
      v21 = v73 + 1;
      __asm { fistp   [esp+134h+var_134] }
      v104 = v21 - v74;
      v108 = -500;
      v118 = 1;
      while ( v108 < 500 )
      {
        v111 = v114;
        v116 = v119;
        v131 = v128;
        v135 = v129;
        v58 = (_DWORD *)(dword_64F1A4 + 84 * v107);
        v82[0] = *v58++;
        v82[1] = *v58;
        v82[2] = v58[1];
        sub_4E9830(v19, v120 + 8);
        __asm
        {
          fcomp   dbl_599B7B
          fnstsw  ax
        }
        if ( (_AX & 0x100) != 0 || (_AX & 0x4000) != 0 )
        {
          v84 = *(_DWORD *)(dword_64F1A4 + 84 * v107 + 36);
          v83[0] = v84;
          v85 = *(_DWORD *)(dword_64F1A4 + 84 * v107 + 40);
          v83[1] = v85;
          v86 = *(_DWORD *)(dword_64F1A4 + 84 * v107 + 44);
          v83[2] = v86;
          v136 = dword_80BB30[v107];
          v137 = dword_80E0B0[v107];
          __asm { fld     [ebp+82h+var_24] }
          v22 = (float *)&v84;
          _EAX = &v84;
          __asm { fadd    flt_599B83 }
          v24 = (float *)&v84;
          __asm
          {
            fld     dword ptr [eax]
            fmul    st, st(1)
            fld     dword ptr [eax+4]
            fmul    st, st(2)
            fld     dword ptr [eax+8]
            fmul    st, st(3)
            fstp    dword ptr [ebx+8]
          }
          v22[2] = _ET1;
          __asm { fstp    dword ptr [ebx+4] }
          v22[1] = _ET1;
          __asm { fstp    dword ptr [ebx] }
          *v22 = _ET1;
          __asm { ffree   st }
          _EBX = &v84;
          _EAX = v82;
          __asm
          {
            fld     dword ptr [eax]
            fadd    dword ptr [ebx]
            fld     dword ptr [eax+4]
            fadd    dword ptr [ebx+4]
            fld     dword ptr [eax+8]
            fadd    dword ptr [ebx+8]
            fstp    dword ptr [ecx+8]
          }
          v24[2] = _ET1;
          __asm { fstp    dword ptr [ecx+4] }
          v24[1] = _ET1;
          __asm { fstp    dword ptr [ecx] }
          *v24 = _ET1;
          v33 = (float *)&v84;
          _EAX = &v84;
          _EBX = v120 + 8;
          __asm
          {
            fld     dword ptr [eax]
            fsub    dword ptr [ebx]
            fld     dword ptr [eax+4]
            fsub    dword ptr [ebx+4]
            fld     dword ptr [eax+8]
            fsub    dword ptr [ebx+8]
            fstp    dword ptr [ecx+8]
          }
          v33[2] = _ET1;
          __asm { fstp    dword ptr [ecx+4] }
          v33[1] = _ET1;
          __asm { fstp    dword ptr [ecx] }
          *v33 = _ET1;
          sub_5470C0();
          __asm { fstp    [ebp+82h+var_F0] }
          sub_5470C0();
          __asm { fstp    [ebp+82h+var_EC] }
          sub_5470C0();
          __asm
          {
            fstp    [ebp+82h+var_E8]
            fld     [ebp+82h+var_F0]
            fmul    [ebp+82h+var_74]
            fmul    [ebp+82h+var_54]
            fmul    dbl_599B8B
            fmul    [ebp+82h+var_1C]
            fmul    dbl_599B6B
            fld     [ebp+82h+var_54]
            fmul    flt_599B57
            fadd    [ebp+82h+var_94]
            faddp   st(1), st
            fstp    [ebp+82h+var_80]
            fld     [ebp+82h+var_E8]
            fchs
            fmul    [ebp+82h+var_74]
            fmul    [ebp+82h+var_50]
            fmul    dbl_599B8B
            fmul    dbl_599B6B
            fld     [ebp+82h+var_50]
            fmul    flt_599B57
            fadd    [ebp+82h+var_58]
            faddp   st(1), st
            fstp    [ebp+82h+var_6C]
          }
          if ( v118 == 0 )
          {
            v90 = v111;
            v91 = v116;
            v92 = v114;
            v93 = v119;
            v98 = v114;
            v99 = v119;
            v100 = v111;
            v101 = v116;
            sub_4DACE0(v111, v116, v114, v119, -1895760128);
          }
          __asm { fld     [ebp+82h+var_28] }
          v39 = (float *)v83;
          _EAX = v83;
          __asm { fadd    flt_599B83 }
          v41 = (float *)v83;
          __asm
          {
            fchs
            fld     dword ptr [eax]
            fmul    st, st(1)
            fld     dword ptr [eax+4]
            fmul    st, st(2)
            fld     dword ptr [eax+8]
            fmul    st, st(3)
            fstp    dword ptr [ebx+8]
          }
          v39[2] = _ET1;
          __asm { fstp    dword ptr [ebx+4] }
          v39[1] = _ET1;
          __asm { fstp    dword ptr [ebx] }
          *v39 = _ET1;
          __asm { ffree   st }
          _EBX = v83;
          _EAX = v82;
          __asm
          {
            fld     dword ptr [eax]
            fadd    dword ptr [ebx]
            fld     dword ptr [eax+4]
            fadd    dword ptr [ebx+4]
            fld     dword ptr [eax+8]
            fadd    dword ptr [ebx+8]
            fstp    dword ptr [ecx+8]
          }
          v41[2] = _ET1;
          __asm { fstp    dword ptr [ecx+4] }
          v41[1] = _ET1;
          __asm { fstp    dword ptr [ecx] }
          *v41 = _ET1;
          v50 = (float *)v83;
          _EAX = v83;
          _EBX = v120 + 8;
          __asm
          {
            fld     dword ptr [eax]
            fsub    dword ptr [ebx]
            fld     dword ptr [eax+4]
            fsub    dword ptr [ebx+4]
            fld     dword ptr [eax+8]
            fsub    dword ptr [ebx+8]
            fstp    dword ptr [ecx+8]
          }
          v50[2] = _ET1;
          __asm { fstp    dword ptr [ecx+4] }
          v50[1] = _ET1;
          __asm { fstp    dword ptr [ecx] }
          *v50 = _ET1;
          sub_5470C0();
          __asm { fstp    [ebp+82h+var_F0] }
          sub_5470C0();
          __asm { fstp    [ebp+82h+var_EC] }
          sub_5470C0();
          __asm
          {
            fstp    [ebp+82h+var_E8]
            fld     [ebp+82h+var_F0]
            fmul    [ebp+82h+var_74]
            fmul    [ebp+82h+var_54]
            fld     dbl_599B8B
            fxch    st(1)
            fmul    st, st(1)
            fmul    [ebp+82h+var_1C]
            fld     dbl_599B6B
            fxch    st(1)
            fmul    st, st(1)
            fld     flt_599B57
            fld     [ebp+82h+var_54]
            fmul    st, st(1)
            fadd    [ebp+82h+var_94]
            faddp   st(2), st
            fxch    st(1)
            fstp    [ebp+82h+var_48]
            fld     [ebp+82h+var_E8]
            fchs
            fmul    [ebp+82h+var_74]
            fmul    [ebp+82h+var_50]
            fmulp   st(3), st
            fxch    st(2)
            fmulp   st(1), st
            fld     [ebp+82h+var_50]
            fmulp   st(2), st
            fxch    st(1)
            fadd    [ebp+82h+var_58]
            faddp   st(1), st
            fstp    [ebp+82h+var_44]
          }
          if ( v118 == 0 )
          {
            v90 = v131;
            v91 = v135;
            v92 = v128;
            v93 = v129;
            v100 = v128;
            v101 = v129;
            v98 = v131;
            v99 = v135;
            sub_4DACE0(v131, v135, v128, v129, -1895760128);
          }
          v118 = 0;
          v56 = v104 + v107;
          v57 = v104 + v107;
          if ( v104 < 0 )
          {
            if ( v56 < 0 )
              v57 += dword_65A9D0;
          }
          else if ( v56 >= dword_65A9D0 )
          {
            v57 -= dword_65A9D0;
          }
        }
        else
        {
          v118 = 1;
          v57 = v107 + 1;
          if ( v107 + 1 >= dword_65A9D0 )
            v57 -= dword_65A9D0;
        }
        v107 = v57;
        v108 += v104;
      }
      __asm
      {
        fld     [ebp+82h+var_88]
        fmul    [ebp+82h+var_74]
        fmul    [ebp+82h+var_54]
        fld     dbl_599B8B
        fxch    st(1)
        fmul    st, st(1)
        fmul    [ebp+82h+var_1C]
        fld     dbl_599B6B
        fxch    st(1)
        fmul    st, st(1)
        fld     flt_599B57
        fld     [ebp+82h+var_54]
        fmul    st, st(1)
        fadd    [ebp+82h+var_94]
        faddp   st(2), st
        fxch    st(1)
        fstp    [ebp+82h+var_80]
        fld     [ebp+82h+var_4C]
        fchs
        fmul    [ebp+82h+var_74]
        fmul    [ebp+82h+var_50]
        fmul    st, st(3)
        fmulp   st(2), st
        fmul    [ebp+82h+var_50]
        fadd    [ebp+82h+var_58]
        faddp   st(1), st
        fstp    [ebp+82h+var_6C]
      }
      _EAX = v115;
      __asm
      {
        fld     dword ptr [eax+90h]
        fmul    st, st(1)
      }
      v145 = v122;
      __asm
      {
        fild    [ebp+82h+var_4]
        fmulp   st(1), st
        fmul    dbl_599B93
        fmul    [ebp+82h+var_74]
        fstp    [ebp+82h+var_90]
      }
      _EAX = v115;
      __asm { fmul    dword ptr [eax+98h] }
      v145 = v121;
      __asm
      {
        fild    [ebp+82h+var_4]
        fmulp   st(1), st
        fmul    dbl_599B9B
        fmul    [ebp+82h+var_74]
        fstp    [ebp+82h+var_AC]
      }
      if ( v110 < 1056964608 )
        *(float *)&v110 = 0.5;
      if ( v103 < 1056964608 )
        *(float *)&v103 = 0.5;
      _EAX = v115;
      __asm
      {
        fld     [ebp+82h+var_1C]
        fmul    dword ptr [eax+160h]
      }
      __asm { fstp    [esp+138h+var_138]; float }
      sub_547250(v70, *(float *)(v115 + 360));
      __asm { fstp    [ebp+82h+var_4] }
      _EAX = v120;
      __asm
      {
        fld     [ebp+82h+var_1C]
        fmul    dword ptr [eax+160h]
      }
      __asm { fstp    [esp+138h+var_138]; float }
      sub_547250(v71, *(float *)(v120 + 360));
      __asm
      {
        fsubr   [ebp+82h+var_4]
        fstp    [ebp+82h+var_20]
        fld     [ebp+82h+var_20]
      }
      __asm { fstp    [esp+134h+var_134]; float }
      sub_5471C0(v75);
      __asm
      {
        fstp    [ebp+82h+var_84]
        fld     [ebp+82h+var_20]
      }
      __asm { fstp    [esp+134h+var_134]; float }
      sub_5471E0(v76);
      __asm
      {
        fstp    [ebp+82h+var_40]
        fld     [ebp+82h+var_90]
        fchs
        fmul    [ebp+82h+var_40]
        fadd    [ebp+82h+var_80]
        fld     [ebp+82h+var_AC]
        fchs
        fmul    [ebp+82h+var_84]
        fsubp   st(1), st
        fstp    [ebp+82h+var_E4]
        fld     [ebp+82h+var_90]
        fchs
        fmul    [ebp+82h+var_84]
        fadd    [ebp+82h+var_6C]
        fld     [ebp+82h+var_AC]
        fchs
        fmul    [ebp+82h+var_40]
        faddp   st(1), st
        fstp    [ebp+82h+var_E0]
        fld     [ebp+82h+var_90]
        fmul    [ebp+82h+var_40]
        fadd    [ebp+82h+var_80]
        fld     [ebp+82h+var_AC]
        fchs
        fmul    [ebp+82h+var_84]
        fsubp   st(1), st
        fstp    [ebp+82h+var_DC]
        fld     [ebp+82h+var_90]
        fmul    [ebp+82h+var_84]
        fadd    [ebp+82h+var_6C]
        fld     [ebp+82h+var_AC]
        fchs
        fmul    [ebp+82h+var_40]
        faddp   st(1), st
        fstp    [ebp+82h+var_D8]
        fld     [ebp+82h+var_90]
        fmul    [ebp+82h+var_40]
        fadd    [ebp+82h+var_80]
        fld     [ebp+82h+var_AC]
        fmul    [ebp+82h+var_84]
        fsubp   st(1), st
        fstp    [ebp+82h+var_D4]
        fld     [ebp+82h+var_90]
        fmul    [ebp+82h+var_84]
        fadd    [ebp+82h+var_6C]
        fld     [ebp+82h+var_AC]
        fmul    [ebp+82h+var_40]
        faddp   st(1), st
        fstp    [ebp+82h+var_D0]
        fld     [ebp+82h+var_90]
        fchs
        fmul    [ebp+82h+var_40]
        fadd    [ebp+82h+var_80]
        fld     [ebp+82h+var_AC]
        fmul    [ebp+82h+var_84]
        fsubp   st(1), st
        fstp    [ebp+82h+var_CC]
        fld     [ebp+82h+var_90]
        fchs
        fmul    [ebp+82h+var_84]
        fadd    [ebp+82h+var_6C]
        fld     [ebp+82h+var_AC]
        fmul    [ebp+82h+var_40]
        faddp   st(1), st
        fstp    [ebp+82h+var_C8]
      }
      v100 = v92;
      v101 = v93;
      v98 = v90;
      v99 = v91;
      sub_4DA810(v90, v91, v92, v93, v94, v95, v96, v97, 1, -1895760128);
      __asm
      {
        fld     flt_599B57
        fld     [ebp+82h+var_54]
        fmul    st, st(1)
        fadd    [ebp+82h+var_94]
        fstp    [ebp+82h+var_80]
        fmul    [ebp+82h+var_50]
        fadd    [ebp+82h+var_58]
        fstp    [ebp+82h+var_6C]
      }
      _EAX = v120;
      __asm
      {
        fld     dbl_599B8B
        fld     dword ptr [eax+90h]
        fmul    st, st(1)
      }
      v145 = v122;
      __asm
      {
        fild    [ebp+82h+var_4]
        fmulp   st(1), st
        fmul    dbl_599B93
        fmul    [ebp+82h+var_74]
        fstp    [ebp+82h+var_90]
      }
      _EAX = v120;
      __asm { fmul    dword ptr [eax+98h] }
      v145 = v121;
      __asm
      {
        fild    [ebp+82h+var_4]
        fmulp   st(1), st
        fmul    dbl_599B9B
        fmul    [ebp+82h+var_74]
        fstp    [ebp+82h+var_AC]
      }
      if ( v110 < 1056964608 )
        *(float *)&v110 = 0.5;
      if ( v103 < 1056964608 )
        *(float *)&v103 = 0.5;
      __asm
      {
        fld     [ebp+82h+var_80]
        fsub    [ebp+82h+var_90]
        fstp    [ebp+82h+var_E4]
        fld     [ebp+82h+var_6C]
        fsub    [ebp+82h+var_AC]
        fstp    [ebp+82h+var_E0]
        fld     [ebp+82h+var_80]
        fadd    [ebp+82h+var_90]
        fstp    [ebp+82h+var_DC]
        fld     [ebp+82h+var_6C]
        fsub    [ebp+82h+var_AC]
        fstp    [ebp+82h+var_D8]
        fld     [ebp+82h+var_80]
        fadd    [ebp+82h+var_90]
        fstp    [ebp+82h+var_D4]
        fld     [ebp+82h+var_6C]
        fadd    [ebp+82h+var_AC]
        fstp    [ebp+82h+var_D0]
        fld     [ebp+82h+var_80]
        fsub    [ebp+82h+var_90]
        fstp    [ebp+82h+var_CC]
        fld     [ebp+82h+var_6C]
        fadd    [ebp+82h+var_AC]
        fstp    [ebp+82h+var_C8]
      }
      v100 = v92;
      v101 = v93;
      v98 = v90;
      v99 = v91;
      sub_4DA810(v90, v91, v92, v93, v94, v95, v96, v97, 1, -1895760128);
      sub_51A120(v121, v102);
      return sub_469170(0x68u, 0);
    }
  }
  return result;
}
