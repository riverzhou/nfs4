int __userpurge sub_4E2960@<eax>(
        _DWORD *a1@<eax>,
        int a2@<ecx>,
        float a3,
        float a4,
        float a5,
        int a6,
        _DWORD *a7,
        float a8,
        int a9,
        int a10)
{
  int v16; // ecx
  float *v18; // ecx
  float *v23; // ebx
  float *v29; // ebx
  int v36; // eax
  int v39; // eax
  int v41; // eax
  float *v43; // eax
  int v46; // eax
  int v49; // eax
  int v52; // eax
  float *v55; // eax
  int v58; // eax
  int v61; // eax
  int v64; // eax
  float *v67; // eax
  int v70; // eax
  int v73; // eax
  int v76; // eax
  float *v79; // eax
  int v82; // eax
  int v85; // eax
  int v88; // eax
  float v91; // [esp+0h] [ebp-FEh] BYREF
  char v93; // [esp+14h] [ebp-EAh]
  char v96; // [esp+34h] [ebp-CAh]
  char v99; // [esp+54h] [ebp-AAh]
  unsigned __int8 v102; // [esp+74h] [ebp-8Ah]
  float v104[11]; // [esp+84h] [ebp-7Ah]
  char v105; // [esp+B0h] [ebp-4Eh] BYREF
  _BYTE v106[36]; // [esp+D4h] [ebp-2Ah] BYREF
  int v108; // [esp+108h] [ebp+Ah]
  int v111; // [esp+114h] [ebp+16h]
  char v113; // [esp+11Ch] [ebp+1Eh] BYREF
  int v114; // [esp+120h] [ebp+22h]
  int i; // [esp+130h] [ebp+32h]
  _DWORD *v116; // [esp+134h] [ebp+36h]
  float v118; // [esp+13Ch] [ebp+3Eh]
  int v119; // [esp+140h] [ebp+42h]
  int v121; // [esp+148h] [ebp+4Ah]
  int v122; // [esp+14Ch] [ebp+4Eh]
  int v123; // [esp+150h] [ebp+52h]
  int v124; // [esp+154h] [ebp+56h]
  float *v125; // [esp+158h] [ebp+5Ah]
  int v126; // [esp+15Ch] [ebp+5Eh]

  v116 = a1;
  v119 = 0;
  if ( dword_7C3D44 != 2 && dword_7C4CFC != 0 && sub_439AB0(a2, *a7) == 0 && *v116 != 1 && a7[16] != 0 && a7[19] == 0 )
  {
    v126 = *(_BYTE *)(a7[17] + 8) & 0x1F;
    if ( dword_5BFE0C[216 * sub_5425F0() + 9 * v126] == 10 )
    {
      __asm
      {
        fld     [ebp+62h+arg_14]
        fld     st
        fmul    dbl_599FD7
        fstp    st(1)
        fstp    [ebp+62h+arg_14]
      }
      _EAX = v116;
      __asm
      {
        fld     [ebp+62h+arg_0]
        fsub    dword ptr [eax+8]
        fstp    [ebp+62h+var_5C]
      }
      v108 = 0;
      _EAX = v116;
      __asm
      {
        fld     [ebp+62h+arg_8]
        fsub    dword ptr [eax+10h]
        fstp    [ebp+62h+var_54]
        fld     [ebp+62h+var_54]
        fld     [ebp+62h+var_5C]
        fmul    st, st
        fxch    st(1)
        fmul    st, st
        fadd    st, st(1)
        fsqrt
        ffree   st(1)
        fstp    [ebp+62h+var_24]
      }
      if ( fabs(v118) != 0.0 )
      {
        __asm
        {
          fld1
          fdiv    [ebp+62h+var_24]
          fstp    [ebp+62h+var_1C]
          fld     [ebp+62h+var_5C]
          fmul    [ebp+62h+var_1C]
          fstp    [ebp+62h+var_5C]
          fld     [ebp+62h+var_54]
          fmul    [ebp+62h+var_1C]
          fstp    [ebp+62h+var_54]
        }
        _EAX = a9;
        __asm
        {
          fld     dword ptr [eax+20h]
          fmul    [ebp+62h+var_54]
        }
        _EAX = a9;
        __asm
        {
          fld     dword ptr [eax+18h]
          fmul    [ebp+62h+var_5C]
          faddp   st(1), st
          fchs
          fmul    [ebp+62h+var_24]
          fstp    [ebp+62h+var_24]
        }
        if ( a10 == 0 )
          v118 = -v118;
        __asm
        {
          fld     [ebp+62h+var_54]
          fchs
          fmul    [ebp+62h+arg_14]
          fstp    [ebp+62h+var_50]
        }
        v111 = 0;
        __asm
        {
          fld     [ebp+62h+var_5C]
          fmul    [ebp+62h+arg_14]
          fstp    [ebp+62h+var_48]
          fld     flt_599FDF
          fld     [ebp+62h+arg_14]
          fld     [ebp+62h+var_24]
          fmul    dbl_599FE7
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
          fchs
          fstp    [ebp+62h+var_28]
          fld     [ebp+62h+var_5C]
          fmul    [ebp+62h+var_28]
          fstp    [ebp+62h+var_5C]
          fld     [ebp+62h+var_54]
          fmul    [ebp+62h+var_28]
          fstp    [ebp+62h+var_54]
          fld     [ebp+62h+arg_0]
          fsub    [ebp+62h+var_50]
          fstp    [ebp+62h+var_E0]
        }
        v104[0] = a4;
        __asm
        {
          fld     [ebp+62h+arg_8]
          fsub    [ebp+62h+var_48]
          fstp    [ebp+62h+var_D8]
          fld     [ebp+62h+arg_0]
          fadd    [ebp+62h+var_50]
          fstp    [ebp+62h+var_D4]
        }
        v104[3] = a4;
        __asm
        {
          fld     [ebp+62h+arg_8]
          fadd    [ebp+62h+var_48]
          fstp    [ebp+62h+var_CC]
          fld     [ebp+62h+arg_0]
          fadd    [ebp+62h+var_50]
          fadd    [ebp+62h+var_5C]
          fstp    [ebp+62h+var_C8]
        }
        v104[6] = a4;
        __asm
        {
          fld     [ebp+62h+arg_8]
          fadd    [ebp+62h+var_48]
          fadd    [ebp+62h+var_54]
          fstp    [ebp+62h+var_C0]
          fld     [ebp+62h+arg_0]
          fsub    [ebp+62h+var_50]
          fadd    [ebp+62h+var_5C]
          fstp    [ebp+62h+var_BC]
        }
        v104[9] = a4;
        __asm
        {
          fld     [ebp+62h+arg_8]
          fsub    [ebp+62h+var_48]
          fadd    [ebp+62h+var_54]
          fstp    [ebp+62h+var_B4]
        }
        sub_4395F0();
        sub_546FE0(0, v106);
        for ( i = v16; i < 4; ++i )
        {
          _EBX = a7[5];
          v18 = (float *)&v113;
          _EAX = &v104[3 * i - 1];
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
          v18[2] = _ET1;
          __asm { fstp    dword ptr [ecx+4] }
          v18[1] = _ET1;
          __asm { fstp    dword ptr [ecx] }
          *v18 = _ET1;
          v23 = (float *)&v113;
          _EDX = v106;
          _EAX = &v113;
          __asm
          {
            fld     dword ptr [eax]
            fmul    dword ptr [edx]
            fld     dword ptr [eax]
            fmul    dword ptr [edx+4]
            fld     dword ptr [eax]
            fmul    dword ptr [edx+8]
            fxch    st(2)
            fld     dword ptr [eax+4]
            fmul    dword ptr [edx+0Ch]
            fld     dword ptr [eax+4]
            fmul    dword ptr [edx+10h]
            fld     dword ptr [eax+4]
            fmul    dword ptr [edx+14h]
            fxch    st(2)
            faddp   st(3), st
            faddp   st(3), st
            faddp   st(3), st
            fld     dword ptr [eax+8]
            fmul    dword ptr [edx+18h]
            fld     dword ptr [eax+8]
            fmul    dword ptr [edx+1Ch]
            fld     dword ptr [eax+8]
            fmul    dword ptr [edx+20h]
            fxch    st(2)
            faddp   st(3), st
            faddp   st(3), st
            faddp   st(3), st
            fstp    dword ptr [ebx]
          }
          *v23 = _ET1;
          __asm { fstp    dword ptr [ebx+4] }
          v23[1] = _ET1;
          __asm { fstp    dword ptr [ebx+8] }
          v23[2] = _ET1;
          v114 = 0;
          v29 = (float *)&v113;
          _EDX = &v105;
          _EAX = &v113;
          __asm
          {
            fld     dword ptr [eax]
            fmul    dword ptr [edx]
            fld     dword ptr [eax]
            fmul    dword ptr [edx+4]
            fld     dword ptr [eax]
            fmul    dword ptr [edx+8]
            fxch    st(2)
            fld     dword ptr [eax+4]
            fmul    dword ptr [edx+0Ch]
            fld     dword ptr [eax+4]
            fmul    dword ptr [edx+10h]
            fld     dword ptr [eax+4]
            fmul    dword ptr [edx+14h]
            fxch    st(2)
            faddp   st(3), st
            faddp   st(3), st
            faddp   st(3), st
            fld     dword ptr [eax+8]
            fmul    dword ptr [edx+18h]
            fld     dword ptr [eax+8]
            fmul    dword ptr [edx+1Ch]
            fld     dword ptr [eax+8]
            fmul    dword ptr [edx+20h]
            fxch    st(2)
            faddp   st(3), st
            faddp   st(3), st
            faddp   st(3), st
            fstp    dword ptr [ebx]
          }
          *v29 = _ET1;
          __asm { fstp    dword ptr [ebx+4] }
          v29[1] = _ET1;
          __asm { fstp    dword ptr [ebx+8] }
          v29[2] = _ET1;
          _EAX = a7[5];
          __asm
          {
            fld     [ebp+62h+var_40]
            fadd    dword ptr [eax+4]
            fadd    flt_5BEE58
          }
          v36 = 3 * i;
          __asm { fstp    [ebp+eax*4+62h+var_DC] }
          v104[v36] = _ET1;
        }
        sub_454100(&v91);
        if ( (v102 & (unsigned __int8)(v93 & v96 & v99)) == 0 )
        {
          if ( (((unsigned __int8)(v96 | v93 | v99) | v102) & 0x10) != 0 )
            goto LABEL_28;
          __asm
          {
            fld     [ebp+62h+var_120]
            fsub    [ebp+62h+var_140]
            fld     [ebp+62h+var_15C]
            fsub    [ebp+62h+var_13C]
            fmulp   st(1), st
            fld     [ebp+62h+var_11C]
            fsub    [ebp+62h+var_13C]
            fld     [ebp+62h+var_160]
            fsub    [ebp+62h+var_140]
            fmulp   st(1), st
            fcompp
            fnstsw  ax
          }
          v39 = (_AX & 0x100) == 0 && (_AX & 0x4000) == 0;
          if ( dword_686370 != v39 )
          {
            __asm
            {
              fld     [ebp+62h+var_100]
              fsub    [ebp+62h+var_120]
              fld     [ebp+62h+var_15C]
              fsub    [ebp+62h+var_11C]
              fmulp   st(1), st
              fld     [ebp+62h+var_FC]
              fsub    [ebp+62h+var_11C]
              fld     [ebp+62h+var_160]
              fsub    [ebp+62h+var_120]
              fmulp   st(1), st
              fcompp
              fnstsw  ax
            }
            v41 = (_AX & 0x100) == 0 && (_AX & 0x4000) == 0;
            if ( dword_686370 != v41 )
            {
LABEL_28:
              v119 = dword_828FD8;
              dword_828FD8 += 223;
              LOBYTE(dword_828FD8) = dword_828FD8 & 0xE0;
              if ( dword_828FD8 - dword_828FD0 <= dword_828FD4 )
              {
                v121 = v119 + 64;
                v122 = v119 + 96;
                v123 = v119 + 128;
                v124 = v119 + 160;
                v125 = &v91;
                *(_WORD *)(v119 + 4) = 0;
                *(_DWORD *)v119 = 0;
                *(_WORD *)(v119 + 6) = 129;
                *(_DWORD *)(v119 + 24) = &unk_8AA3D0;
                *(_DWORD *)(v119 + 8) = v121;
                *(_DWORD *)(v119 + 12) = v122;
                *(_DWORD *)(v119 + 16) = v123;
                *(_DWORD *)(v119 + 20) = v124;
                *(float *)(v119 + 28) = v118;
                _EAX = v125;
                __asm { fld     dword ptr [eax] }
                v43 = (float *)v121;
                __asm { fstp    dword ptr [eax] }
                *v43 = _ET1;
                _EAX = v125;
                __asm { fld     dword ptr [eax+4] }
                v46 = v121;
                __asm { fstp    dword ptr [eax+4] }
                *(float *)(v46 + 4) = _ET1;
                _EAX = v125;
                __asm { fld     dword ptr [eax+8] }
                v49 = v121;
                __asm { fstp    dword ptr [eax+8] }
                *(float *)(v49 + 8) = _ET1;
                _EAX = v125;
                __asm { fld     dword ptr [eax+0Ch] }
                v52 = v121;
                __asm { fstp    dword ptr [eax+0Ch] }
                *(float *)(v52 + 12) = _ET1;
                *(float *)(v121 + 20) = v125[5];
                *(_DWORD *)(v121 + 16) = a6;
                v125 += 8;
                _EAX = v125;
                __asm { fld     dword ptr [eax] }
                v55 = (float *)v122;
                __asm { fstp    dword ptr [eax] }
                *v55 = _ET1;
                _EAX = v125;
                __asm { fld     dword ptr [eax+4] }
                v58 = v122;
                __asm { fstp    dword ptr [eax+4] }
                *(float *)(v58 + 4) = _ET1;
                _EAX = v125;
                __asm { fld     dword ptr [eax+8] }
                v61 = v122;
                __asm { fstp    dword ptr [eax+8] }
                *(float *)(v61 + 8) = _ET1;
                _EAX = v125;
                __asm { fld     dword ptr [eax+0Ch] }
                v64 = v122;
                __asm { fstp    dword ptr [eax+0Ch] }
                *(float *)(v64 + 12) = _ET1;
                *(float *)(v122 + 20) = v125[5];
                *(_DWORD *)(v122 + 16) = a6;
                v125 += 8;
                _EAX = v125;
                __asm { fld     dword ptr [eax] }
                v67 = (float *)v123;
                __asm { fstp    dword ptr [eax] }
                *v67 = _ET1;
                _EAX = v125;
                __asm { fld     dword ptr [eax+4] }
                v70 = v123;
                __asm { fstp    dword ptr [eax+4] }
                *(float *)(v70 + 4) = _ET1;
                _EAX = v125;
                __asm { fld     dword ptr [eax+8] }
                v73 = v123;
                __asm { fstp    dword ptr [eax+8] }
                *(float *)(v73 + 8) = _ET1;
                _EAX = v125;
                __asm { fld     dword ptr [eax+0Ch] }
                v76 = v123;
                __asm { fstp    dword ptr [eax+0Ch] }
                *(float *)(v76 + 12) = _ET1;
                *(float *)(v123 + 20) = v125[5];
                *(_DWORD *)(v123 + 16) = a6;
                v125 += 8;
                _EAX = v125;
                __asm { fld     dword ptr [eax] }
                v79 = (float *)v124;
                __asm { fstp    dword ptr [eax] }
                *v79 = _ET1;
                _EAX = v125;
                __asm { fld     dword ptr [eax+4] }
                v82 = v124;
                __asm { fstp    dword ptr [eax+4] }
                *(float *)(v82 + 4) = _ET1;
                _EAX = v125;
                __asm { fld     dword ptr [eax+8] }
                v85 = v124;
                __asm { fstp    dword ptr [eax+8] }
                *(float *)(v85 + 8) = _ET1;
                _EAX = v125;
                __asm { fld     dword ptr [eax+0Ch] }
                v88 = v124;
                __asm { fstp    dword ptr [eax+0Ch] }
                *(float *)(v88 + 12) = _ET1;
                *(float *)(v124 + 20) = v125[5];
                *(_DWORD *)(v124 + 16) = a6;
                return v119;
              }
              sub_4010E0(aRenderGettmRam_2);
            }
          }
        }
      }
    }
  }
  return 0;
}
