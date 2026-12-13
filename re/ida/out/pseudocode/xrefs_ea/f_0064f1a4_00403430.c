int __usercall sub_403430@<eax>(int a1@<eax>)
{
  int v1; // eax
  int v2; // eax
  int v3; // eax
  int v4; // eax
  int v5; // eax
  int v10; // eax
  int v16; // eax
  int v19; // eax
  int v21; // ecx
  unsigned int v22; // edx
  int v26; // eax
  int result; // eax
  int i; // [esp+0h] [ebp-1Ch]
  int v31; // [esp+8h] [ebp-14h]
  int v32; // [esp+Ch] [ebp-10h]
  int v33; // [esp+10h] [ebp-Ch]
  int v34; // [esp+10h] [ebp-Ch]
  int v35; // [esp+14h] [ebp-8h]
  int v36; // [esp+18h] [ebp-4h]

  v31 = *(_DWORD *)(a1 + 1908);
  *(_DWORD *)(a1 + 248) = *(int *)v31 >> 16;
  while ( 1 )
  {
    v32 = *(_DWORD *)(a1 + 248);
    if ( sub_41DDA0() == 0 )
      break;
    if ( dword_7C4CF0 != ((*(_BYTE *)(a1 + 1449) & 2) == 0) )
    {
      if ( *(_DWORD *)(a1 + 248) + 10 >= dword_65A9D0 )
      {
        if ( dword_7C4CF0 != ((*(_BYTE *)(a1 + 1449) & 2) == 0) )
          v1 = 10;
        else
          v1 = -10;
        v2 = *(_DWORD *)(a1 + 248) + v1 - dword_65A9D0;
        goto LABEL_22;
      }
      if ( dword_7C4CF0 != ((*(_BYTE *)(a1 + 1449) & 2) == 0) )
        v3 = 10;
      else
        v3 = -10;
      *(_DWORD *)(a1 + 248) += v3;
    }
    else if ( *(_DWORD *)(a1 + 248) - 10 >= 0 )
    {
      if ( dword_7C4CF0 != ((*(_BYTE *)(a1 + 1449) & 2) == 0) )
        v5 = 10;
      else
        v5 = -10;
      v2 = *(_DWORD *)(a1 + 248) + v5;
LABEL_22:
      *(_DWORD *)(a1 + 248) = v2;
    }
    else
    {
      if ( dword_7C4CF0 != ((*(_BYTE *)(a1 + 1449) & 2) == 0) )
        v4 = 10;
      else
        v4 = -10;
      *(_DWORD *)(a1 + 248) += dword_65A9D0 + v4;
    }
  }
  if ( *(_BYTE *)(v31 + 6) != 0 )
    *(_BYTE *)(a1 + 1449) |= 2u;
  else
    *(_BYTE *)(a1 + 1449) &= ~2u;
  if ( dword_5CCF34 != 0 )
    *(_BYTE *)(a1 + 1449) &= ~2u;
  if ( dword_7C4CF0 != ((*(_BYTE *)(a1 + 1449) & 2) == 0) && dword_5ACEB0 == 1
    || dword_7C4CF0 != ((*(_BYTE *)(a1 + 1449) & 2) != 0) && dword_5ACEB0 == -1 )
  {
    _ECX = dword_64F1A4;
    v33 = *(_DWORD *)(dword_64F1A4 + 84 * v32 + 60);
    _EAX = 21 * v32;
    __asm
    {
      fild    dword ptr [ecx+eax*4+48h]
      fmul    [ebp+var_C]
      fld     [ebp+var_C]
      fmul    dbl_5910E7
      fsubp   st(1), st
    }
  }
  else
  {
    _ECX = dword_64F1A4;
    v34 = *(_DWORD *)(dword_64F1A4 + 84 * v32 + 56);
    _EAX = 21 * v32;
    __asm
    {
      fild    dword ptr [ecx+eax*4+44h]
      fld     [ebp+var_C]
      fchs
      fmulp   st(1), st
      fld     [ebp+var_C]
      fmul    dbl_5910E7
      faddp   st(1), st
    }
  }
  v10 = a1;
  __asm { fstp    dword ptr [eax+808h] }
  *(float *)(v10 + 2056) = _ET1;
  *(_DWORD *)(a1 + 1504) = 1065353216;
  _EAX = a1;
  __asm { fld     dword ptr [eax+5E0h] }
  _EAX = a1;
  __asm { fadd    dword ptr [eax+808h] }
  __asm { fstp    dword ptr [eax+808h] }
  *(float *)(_EAX + 2056) = _ET1;
  sub_401670(a1, 1.1900001, 0.0);
  _EAX = a1;
  __asm { fld     dword ptr [eax+804h] }
  v16 = a1;
  __asm { fstp    dword ptr [eax+820h] }
  *(float *)(v16 + 2080) = _ET1;
  _EAX = a1;
  __asm
  {
    fld     dword ptr [eax+820h]
    fabs
  }
  v19 = a1;
  __asm { fstp    dword ptr [eax+824h] }
  *(float *)(v19 + 2084) = _ET1;
  *(_DWORD *)(a1 + 1456) = 0;
  *(_BYTE *)(a1 + 1732) &= ~0x10u;
  *(_DWORD *)(a1 + 1772) = 0;
  sub_419780();
  dword_689DBC = dword_5B2C48 * dword_5B2C44;
  v22 = ((dword_5B2C48 * dword_5B2C44) & 0xFFFF00u) >> 8;
  dword_5B2C44 = (unsigned __int16)(dword_5B2C48 * dword_5B2C44);
  *(_DWORD *)(a1 + 1744) = (3 * v22) >> 16;
  v36 = 0;
  for ( i = 0; i < dword_661A80; ++i )
  {
    v35 = *(_DWORD *)(*(_DWORD *)(dword_661C88[i] + 1140) + 384);
    __asm
    {
      fld     [ebp+var_8]
      fcomp   [ebp+var_4]
      fnstsw  ax
    }
    if ( (_AX & 0x100) == 0 && (_AX & 0x4000) == 0 )
      v36 = *(_DWORD *)(*(_DWORD *)(dword_661C88[i] + 1140) + 384);
  }
  __asm
  {
    fld     [ebp+var_4]
    fldz
    fcompp
    fnstsw  ax
  }
  if ( (_AX & 0x100) != 0 )
  {
    _EAX = *(_DWORD *)(a1 + 1140);
    __asm
    {
      fld     dword ptr [eax+180h]
      fld     [ebp+var_4]
      fcom    st(1)
      fnstsw  ax
    }
    if ( (_EAX & 0x100) == 0 && (_EAX & 0x4000) == 0 )
      __asm { fxch    st(1) }
    __asm { ffree   st(1) }
    v26 = a1;
    __asm { fstp    dword ptr [eax+6E4h] }
    *(float *)(v26 + 1764) = _ET1;
  }
  result = a1;
  if ( dword_661A7C - 1 == *(_DWORD *)(a1 + 1736) )
    return sub_409600(v21, 23);
  return result;
}
