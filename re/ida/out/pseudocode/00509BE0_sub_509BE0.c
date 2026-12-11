float *__userpurge sub_509BE0@<eax>(float *result@<eax>, float *a2@<edx>, int a3@<ecx>, float a4, int a5)
{
  float v15; // ecx
  float v16; // ebx
  float v17; // ecx
  float v18; // ebx
  BOOL v22; // eax
  float *v24; // ebx
  float *v29; // ecx
  int v36; // ebx
  int v38; // edx
  int *v41; // esi
  int v42; // eax
  int v43; // eax
  char v44; // bl
  int v45; // eax
  int v54; // eax
  int v63; // eax
  BOOL v64; // eax
  float v65; // [esp+0h] [ebp-DEh]
  float v66; // [esp+0h] [ebp-DEh]
  float v67; // [esp+2Ch] [ebp-B2h]
  float v68; // [esp+34h] [ebp-AAh]
  int v69; // [esp+48h] [ebp-96h]
  float v70; // [esp+48h] [ebp-96h]
  _BYTE v71[96]; // [esp+4Ch] [ebp-92h] BYREF
  _BYTE v72[36]; // [esp+ACh] [ebp-32h]
  int v73[9]; // [esp+D0h] [ebp-Eh]
  int v74; // [esp+F4h] [ebp+16h]
  int v75; // [esp+F8h] [ebp+1Ah]
  int v76; // [esp+FCh] [ebp+1Eh]
  _BYTE v77[8]; // [esp+100h] [ebp+22h] BYREF
  int v78; // [esp+108h] [ebp+2Ah]
  int v79; // [esp+10Ch] [ebp+2Eh]
  int v80; // [esp+110h] [ebp+32h]
  int v81; // [esp+114h] [ebp+36h]
  int v82; // [esp+118h] [ebp+3Ah]
  int v83; // [esp+120h] [ebp+42h]
  int v84; // [esp+124h] [ebp+46h]
  int i; // [esp+128h] [ebp+4Ah]
  float *v86; // [esp+12Ch] [ebp+4Eh]
  int v87; // [esp+130h] [ebp+52h]
  int v90; // [esp+13Ch] [ebp+5Eh]
  float *v91; // [esp+140h] [ebp+62h]
  BOOL v92; // [esp+144h] [ebp+66h]
  float v94; // [esp+14Ch] [ebp+6Eh] BYREF

  v86 = result;
  v91 = a2;
  v87 = 0;
  if ( *((_DWORD *)result + 78) != 0 )
  {
    result = v86;
    if ( *((_DWORD *)v86 + 77) != 0 )
    {
      if ( (dword_8287C0 & 1) != 0 )
        goto LABEL_23;
      sub_43C150();
      __asm
      {
        fmul    dbl_59E21F
        fld     [ebp+7Ah+arg_0]
        fcompp
        fnstsw  ax
      }
      if ( (_AX & 0x100) == 0 || *(_DWORD *)v91 == 1 )
      {
LABEL_23:
        sub_5099C0(a3, v71);
        for ( i = 0; i < 4; ++i )
        {
          *(_DWORD *)&v71[12 * i + 48] = *(_DWORD *)&v71[12 * i];
          *(_DWORD *)&v71[12 * i + 52] = *(_DWORD *)&v71[12 * i + 4];
          *(_DWORD *)&v71[12 * i + 56] = *(_DWORD *)&v71[12 * i + 8];
        }
        for ( i = 0; i < 4; ++i )
        {
          _EAX = 3 * i;
          __asm
          {
            fld     flt_5BEE58
            fadd    [ebp+eax*4+7Ah+var_D8]
            fstp    [ebp+eax*4+7Ah+var_D8]
          }
          *(float *)&v71[4 * _EAX + 52] = _ET1;
        }
        v83 = dword_828FD8;
        dword_828FD8 += 159;
        LOBYTE(dword_828FD8) = dword_828FD8 & 0xE0;
        if ( dword_828FD8 - dword_828FD0 <= dword_828FD4
          && (v87 = dword_828FD8,
              dword_828FD8 += 163,
              LOBYTE(dword_828FD8) = dword_828FD8 & 0xE0,
              dword_828FD8 - dword_828FD0 <= dword_828FD4) )
        {
          _EAX = v86;
          __asm
          {
            fldz
            fcomp   dword ptr [eax+44h]
            fnstsw  ax
          }
          v22 = (BYTE1(_EAX) & 1) == 0 && (BYTE1(_EAX) & 0x40) == 0;
          v92 = v22;
          for ( i = 0; i < 4; ++i )
          {
            _EDX = v91 + 17;
            v24 = (float *)v77;
            _EAX = &v71[12 * i + 48];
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
            *v24 = _ET1;
            __asm { fstp    dword ptr [ebx+4] }
            v24[1] = _ET1;
            __asm { fstp    dword ptr [ebx+8] }
            v24[2] = _ET1;
            v29 = (float *)v77;
            _EAX = v77;
            _EBX = v91 + 14;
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
            v29[2] = _ET1;
            __asm { fstp    dword ptr [ecx+4] }
            v29[1] = _ET1;
            __asm { fstp    dword ptr [ecx] }
            *v29 = _ET1;
            if ( (v78 & 0x7FFFFFFF) == 0 )
              v78 = 931135616;
            __asm
            {
              fld1
              fdiv    [ebp+7Ah+var_50]
              fstp    [ebp+7Ah+var_C]
            }
            _ECX = &v94;
            v36 = 32 * i + v83;
            _EAX = v77;
            __asm
            {
              fld     flt_5B0950
              fmul    dword ptr [ecx]
              fld     flt_5B0954
              fmul    dword ptr [ecx]
            }
            __asm
            {
              fmul    dword ptr [eax+4]
              fxch    st(1)
            }
            *(float *)(v36 + 12) = v94;
            __asm { fmul    dword ptr [eax] }
            v38 = v78;
            __asm
            {
              fld     ds:flt_680F98
              faddp   st(1), st
              fld     ds:flt_680F9C
              faddp   st(2), st
              fstp    dword ptr [ebx]
            }
            *(float *)v36 = _ET1;
            *(_DWORD *)(v36 + 8) = v38;
            __asm { fstp    dword ptr [ebx+4] }
            *(float *)(v36 + 4) = _ET1;
            v41 = (int *)(32 * i + v83);
            v42 = v41[3];
            if ( v42 < 0 || v42 >= dword_680F94 )
            {
              v44 = 16;
            }
            else
            {
              v43 = v41[1];
              v44 = 0;
              if ( v43 < 0 || v43 < dword_680F80 )
              {
                v44 = 8;
              }
              else if ( v43 > dword_680F84 )
              {
                v44 = 4;
              }
              v45 = *v41;
              if ( *v41 < 0 || v45 < dword_680F78 )
              {
                v44 |= 1u;
              }
              else if ( v45 > dword_680F7C )
              {
                v44 |= 2u;
              }
            }
            *(_BYTE *)(v83 + 32 * i + 20) = v44;
          }
          if ( (((unsigned __int8)(*(_BYTE *)(v83 + 84) | *(_BYTE *)(v83 + 20) | *(_BYTE *)(v83 + 52))
               | *(_BYTE *)(v83 + 116))
              & 0x10) != 0 )
            goto LABEL_68;
          _EAX = v83;
          __asm { fld     dword ptr [eax+40h] }
          _EAX = v83;
          __asm { fsub    dword ptr [eax+20h] }
          _EAX = v83;
          __asm { fld     dword ptr [eax+4] }
          _EAX = v83;
          __asm
          {
            fsub    dword ptr [eax+24h]
            fmulp   st(1), st
          }
          _EAX = v83;
          __asm { fld     dword ptr [eax+44h] }
          _EAX = v83;
          __asm { fsub    dword ptr [eax+24h] }
          _EAX = v83;
          __asm { fld     dword ptr [eax] }
          _EAX = v83;
          __asm
          {
            fsub    dword ptr [eax+20h]
            fmulp   st(1), st
            fcompp
            fnstsw  ax
          }
          v54 = (_EAX & 0x100) == 0 && (_EAX & 0x4000) == 0;
          if ( dword_686370 != v54 )
          {
            _EAX = v83;
            __asm { fld     dword ptr [eax+60h] }
            _EAX = v83;
            __asm { fsub    dword ptr [eax+40h] }
            _EAX = v83;
            __asm { fld     dword ptr [eax+4] }
            _EAX = v83;
            __asm
            {
              fsub    dword ptr [eax+44h]
              fmulp   st(1), st
            }
            _EAX = v83;
            __asm { fld     dword ptr [eax+64h] }
            _EAX = v83;
            __asm { fsub    dword ptr [eax+44h] }
            _EAX = v83;
            __asm { fld     dword ptr [eax] }
            _EAX = v83;
            __asm
            {
              fsub    dword ptr [eax+40h]
              fmulp   st(1), st
              fcompp
              fnstsw  ax
            }
            v63 = (_EAX & 0x100) == 0 && (_EAX & 0x4000) == 0;
            v64 = dword_686370 != v63;
          }
          else
          {
            v64 = false;
          }
          result = (float *)(v92 ^ v64);
          if ( result == nullptr )
          {
LABEL_68:
            *(_WORD *)(v87 + 4) = 0;
            *(_DWORD *)v87 = 0;
            *(_WORD *)(v87 + 6) = 128;
            *(_DWORD *)(v87 + 8) = v83;
            *(_DWORD *)(v87 + 12) = v83 + 32;
            *(_DWORD *)(v87 + 16) = v83 + 64;
            *(_DWORD *)(v87 + 20) = v83 + 96;
            *(_DWORD *)(v87 + 24) = a5;
            *(_DWORD *)(v83 + 112) = dword_5BEC68;
            *(_DWORD *)(v83 + 80) = *(_DWORD *)(v83 + 112);
            *(_DWORD *)(v83 + 48) = *(_DWORD *)(v83 + 80);
            *(_DWORD *)(v83 + 16) = *(_DWORD *)(v83 + 48);
            *(_DWORD *)(v87 + 28) = 0;
            result = (float *)sub_510A70();
            if ( v82 != 0 )
            {
              __asm
              {
                fld     [ebp+7Ah+arg_0]
                fsub    ds:flt_86FA94
              }
              __asm { fstp    [esp+110h+var_110]; float }
              return (float *)sub_510D30(v70);
            }
          }
        }
        else
        {
          return (float *)sub_4010E0(aRenderGettmRam_4);
        }
      }
      else
      {
        v84 = dword_5BEC68;
        v74 = *((int *)v86 + 36);
        v75 = *((_DWORD *)v86 + 37);
        v76 = *((int *)v86 + 38);
        sub_509AB0();
        sub_5470C0();
        __asm { fstp    [ebp+7Ah+var_20] }
        sub_5470C0();
        __asm { fstp    [ebp+7Ah+var_8] }
        sub_5470C0();
        __asm { fstp    [ebp+7Ah+var_24] }
        sub_5470C0();
        __asm
        {
          fstp    [ebp+7Ah+var_4]
          fld     [ebp+7Ah+var_20]
          fabs
        }
        _EAX = v86;
        __asm
        {
          fmul    dword ptr [eax+90h]
          fstp    [ebp+7Ah+var_20]
          fld     [ebp+7Ah+var_8]
          fabs
        }
        _EAX = v86;
        __asm
        {
          fmul    dword ptr [eax+94h]
          fstp    [ebp+7Ah+var_8]
          fld     [ebp+7Ah+var_24]
          fabs
        }
        _EAX = v86;
        __asm
        {
          fmul    dword ptr [eax+98h]
          fstp    [ebp+7Ah+var_24]
          fld     [ebp+7Ah+var_4]
          fabs
        }
        _EAX = v86;
        __asm
        {
          fmul    dword ptr [eax+94h]
          fstp    [ebp+7Ah+var_4]
          fld     [ebp+7Ah+var_8]
          fld     [ebp+7Ah+var_20]
          fcom    st(1)
          fnstsw  ax
        }
        if ( (BYTE1(_EAX) & 1) != 0 )
          __asm { fxch    st(1) }
        __asm
        {
          ffree   st(1)
          fadd    flt_59E227
          fstp    [ebp+7Ah+var_64]
          fld     [ebp+7Ah+var_4]
          fld     [ebp+7Ah+var_24]
          fcom    st(1)
          fnstsw  ax
        }
        if ( (_AX & 0x100) != 0 )
          __asm { fxch    st(1) }
        __asm
        {
          ffree   st(1)
          fadd    flt_59E227
          fstp    [ebp+7Ah+var_5C]
        }
        _EAX = v86;
        __asm
        {
          fld     dword ptr [eax+0DCh]
          fmul    flt_59E22B
          fstp    [ebp+7Ah+var_10]
          fld     flt_59E22F
          fldz
          fld     [ebp+7Ah+var_10]
          fcom    st(1)
          fnstsw  ax
        }
        if ( (BYTE1(_EAX) & 1) != 0 )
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
          fld1
          fsubrp  st(1), st
          fstp    [ebp+7Ah+var_10]
          fld     [ebp+7Ah+var_64]
          fmul    [ebp+7Ah+var_10]
          fstp    [ebp+7Ah+var_64]
          fld     [ebp+7Ah+var_5C]
          fmul    [ebp+7Ah+var_10]
          fstp    [ebp+7Ah+var_5C]
        }
        _EAX = v86;
        __asm
        {
          fld     dword ptr [eax+0DCh]
          fmul    flt_59E233
          fstp    [ebp+7Ah+var_10]
          fld     flt_59E22F
          fldz
          fld     [ebp+7Ah+var_10]
          fcom    st(1)
          fnstsw  ax
        }
        if ( (BYTE1(_EAX) & 1) != 0 )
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
          fld1
          fsubrp  st(1), st
          fstp    [ebp+7Ah+var_10]
        }
        __asm
        {
          fld     [ebp+7Ah+var_10]
          fmul    flt_59E237
        }
        __asm { fistp   [esp+110h+var_110] }
        v84 = v84 & 0xFFFFFF | ((v69 * HIBYTE(v84)) << 8) & 0xFF000000;
        v79 = v74;
        v80 = v75;
        v81 = v76;
        v15 = v86[4];
        v16 = v86[3];
        v67 = v86[2];
        qmemcpy(v72, v73, sizeof(v72));
        __asm { fld     [ebp+7Ah+arg_0] }
        __asm { fstp    [esp+158h+var_158]; float }
        sub_5092F0(
          v91,
          0,
          v65,
          *((_DWORD *)v86 + 63),
          v73[0],
          v73[1],
          v73[2],
          v73[3],
          v73[4],
          v73[5],
          v73[6],
          v73[7],
          v73[8],
          v67,
          v16,
          v15,
          v74,
          v75,
          v76,
          v84,
          a5);
        result = nullptr;
        for ( i = 0; i < 8; ++i )
        {
          v90 = *(_DWORD *)(*((_DWORD *)v86 + 77) + 4 * i + 1480);
          if ( v90 != -1 )
          {
            v79 = v74;
            v80 = v75;
            v81 = v76;
            v17 = v86[3];
            v68 = v86[4];
            v18 = v86[2];
            qmemcpy(v72, v73, sizeof(v72));
            __asm { fld     [ebp+7Ah+arg_0] }
            __asm { fstp    [esp+158h+var_158]; float }
            sub_5092F0(
              v91,
              0,
              v66,
              v90,
              v73[0],
              v73[1],
              v73[2],
              v73[3],
              v73[4],
              v73[5],
              v73[6],
              v73[7],
              v73[8],
              v18,
              v17,
              v68,
              v74,
              v75,
              v76,
              v84,
              a5);
          }
          result = (float *)i;
        }
      }
    }
  }
  return result;
}
