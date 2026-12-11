int __usercall sub_521E80@<eax>(_DWORD *a1@<eax>)
{
  int result; // eax
  int v6; // eax
  int v8; // eax
  int v10; // ecx
  int v11; // [esp+14h] [ebp-48h]
  int v13; // [esp+1Ch] [ebp-40h]
  int i; // [esp+20h] [ebp-3Ch]
  int *v15; // [esp+24h] [ebp-38h]
  int *v16; // [esp+28h] [ebp-34h]
  int v17; // [esp+2Ch] [ebp-30h]
  int v18; // [esp+34h] [ebp-28h]
  int v19; // [esp+38h] [ebp-24h]
  int v20; // [esp+40h] [ebp-1Ch]
  _BYTE *v21; // [esp+44h] [ebp-18h]
  unsigned __int8 *v22; // [esp+48h] [ebp-14h]
  _BYTE *j; // [esp+4Ch] [ebp-10h]
  int v24; // [esp+50h] [ebp-Ch]
  int v26; // [esp+58h] [ebp-4h]
  int v27; // [esp+58h] [ebp-4h]

  v11 = 0;
  v16 = nullptr;
  v15 = &dword_5E05B4[378 * (sub_43ADC0() >> 3) + 45];
  sub_43C150();
  __asm { fstp    [ebp+var_44] }
  result = dword_7C3D44;
  if ( dword_7C3D44 != 0 )
  {
    if ( (unsigned int)dword_7C3D44 <= 1 )
    {
      __asm
      {
        fld     [ebp+var_44]
        fld     st
        fmul    dbl_59ED31
        fstp    st(1)
        fstp    [ebp+var_44]
      }
      result = (int)a1;
      if ( *a1 == 1 )
        return result;
    }
    else if ( dword_7C3D44 == 2 )
    {
      return result;
    }
  }
  else if ( *a1 == 1 )
  {
    __asm
    {
      fld     [ebp+var_44]
      fmul    flt_59ED2D
      fstp    [ebp+var_44]
    }
  }
  for ( i = 0; i <= dword_655B9C; ++i )
  {
    v17 = SLOWORD(v15[i]);
    if ( v17 >= 0 && dword_655B9C >= v17 )
    {
      v13 = 13844 * v17 + dword_867504;
      _EAX = v13;
      __asm { fld     dword ptr [eax+8] }
      _EAX = a1;
      __asm { fsub    dword ptr [eax+10h] }
      _EAX = v13;
      __asm { fld     dword ptr [eax] }
      _EAX = a1;
      __asm
      {
        fsub    dword ptr [eax+8]
        fmul    st, st
        fxch    st(1)
        fmul    st, st
        fadd    st, st(1)
        fsqrt
        ffree   st(1)
        fld     [ebp+var_44]
        fmul    flt_59ED39
        fcompp
        fnstsw  ax
      }
      if ( (BYTE1(_EAX) & 1) == 0 && 4 * *(_DWORD *)(v13 + 16) != 0 )
      {
        v18 = *(_DWORD *)(v13 + 16);
        sub_521A50(a1 + 14, &unk_857504);
        v19 = dword_828FD8;
        if ( 192 * v18 + dword_828FD8 - dword_828FD0 <= dword_828FD4 )
        {
          v20 = 0;
          v21 = (_BYTE *)(v13 + 12308);
          v22 = (unsigned __int8 *)(v13 + 12820);
          for ( j = &unk_857504; --v18 != -1; j += 128 )
          {
            if ( (j[116] & (unsigned __int8)(j[84] & j[52] & j[20])) == 0 )
            {
              v24 = *v21 >> 4;
              if ( v11 != 0 )
                *v16 = v19;
              else
                v11 = v19;
              v16 = (int *)v19;
              *(_DWORD *)v19 = 0;
              *(_WORD *)(v19 + 4) = 0;
              *(_WORD *)(v19 + 6) = 192;
              *(_DWORD *)(v19 + 8) = v19 + 64;
              *(_DWORD *)(v19 + 12) = v19 + 96;
              *(_DWORD *)(v19 + 16) = v19 + 128;
              *(_DWORD *)(v19 + 20) = v19 + 160;
              qmemcpy((void *)(v19 + 64), j, 0x20u);
              qmemcpy((void *)(v19 + 96), j + 32, 0x20u);
              qmemcpy((void *)(v19 + 128), j + 64, 0x20u);
              qmemcpy((void *)(v19 + 160), j + 96, 0x20u);
              *(_DWORD *)(v19 + 24) = (char *)&unk_8AA378 + 12 * (*v21 & 0xF);
              *(_DWORD *)(v19 + 88) = 0;
              *(_DWORD *)(v19 + 92) = 0;
              *(_DWORD *)(v19 + 120) = 1065353216;
              *(_DWORD *)(v19 + 124) = 0;
              *(_DWORD *)(v19 + 152) = 1065353216;
              v26 = v24;
              v6 = v19;
              __asm
              {
                fild    [ebp+var_4]
                fstp    dword ptr [eax+9Ch]
              }
              *(float *)(v6 + 156) = _ET1;
              *(_DWORD *)(v19 + 184) = 0;
              v27 = v24;
              v8 = v19;
              __asm
              {
                fild    [ebp+var_4]
                fstp    dword ptr [eax+0BCh]
              }
              *(float *)(v8 + 188) = _ET1;
              *(_DWORD *)(v19 + 112) = (*v22 << 24) | 0xFFFFFF;
              *(_DWORD *)(v19 + 80) = *(_DWORD *)(v19 + 112);
              *(_DWORD *)(v19 + 176) = (v22[1] << 24) | 0xFFFFFF;
              *(_DWORD *)(v19 + 144) = *(_DWORD *)(v19 + 176);
              v19 += 192;
              ++v20;
            }
            ++v21;
            v22 += 2;
          }
          v10 = dword_828FD8 + 192 * v20;
          dword_828FD8 = v10 + 31;
          LOBYTE(dword_828FD8) = (v10 + 31) & 0xE0;
          if ( dword_828FD8 - dword_828FD0 > dword_828FD4 )
            sub_4010E0(aRenderGettmRam_6);
        }
      }
    }
  }
  if ( v16 != nullptr )
    *v16 = 0;
  if ( dword_8287C8 != 0 )
    return sub_510C90(v11, v16);
  else
    return sub_523520(flt_86FA90);
}
