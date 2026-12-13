int __usercall sub_417260@<eax>(int a1@<eax>)
{
  int result; // eax
  int v2; // eax
  int v3; // ecx
  int v4; // eax
  int v5; // ecx
  int v6; // edx
  int v7; // eax
  int v8; // ecx
  int v9; // edx
  int v11; // [esp+4h] [ebp-10h]
  int v12; // [esp+8h] [ebp-Ch]
  float v13; // [esp+Ch] [ebp-8h]
  float v14; // [esp+10h] [ebp-4h]

  if ( dword_7C4CF0 != 0 )
    result = -1;
  else
    result = 1;
  v12 = result;
  if ( dword_853B58 != 0 )
  {
    v2 = *(int *)(a1 + 2042) >> 16;
    if ( v2 <= 0 )
      v2 = -v2;
    if ( v2 >= 100 )
    {
      while ( *(int *)(a1 + 2042) >> 16 > dword_65A9D0 / 2 )
        *(_WORD *)(a1 + 2044) -= dword_65A9D0;
      while ( 1 )
      {
        v3 = *(int *)(a1 + 2042) >> 16;
        if ( v3 >= -dword_65A9D0 / 2 )
          break;
        *(_WORD *)(a1 + 2044) += dword_65A9D0;
      }
      if ( v3 <= 100 )
      {
        v4 = *(int *)(a1 + 2042) >> 16;
        if ( v4 <= -100 )
          LOWORD(v4) = -100;
      }
      else
      {
        LOWORD(v4) = 100;
      }
      *(_WORD *)(a1 + 2044) = v4;
    }
    v5 = -(*(int *)(a1 + 2042) >> 16) * v12;
    v6 = *(_DWORD *)(a1 + 248) + v5;
    v7 = v6;
    if ( v5 < 0 )
    {
      if ( v6 < 0 )
        v7 = dword_65A9D0 + v6;
    }
    else if ( v6 >= dword_65A9D0 )
    {
      v7 = v6 - dword_65A9D0;
    }
    v11 = v7;
    if ( v7 <= *(_DWORD *)(a1 + 248) )
    {
      result = a1;
      if ( *(int *)(a1 + 248) > 500 && v11 <= 150 )
        return result;
    }
    else
    {
      result = a1;
      if ( *(int *)(a1 + 248) <= 150 && v11 > 500 )
        return result;
    }
    sub_448C20();
    v13 = *(float *)&dword_67612C;
    if ( sub_439AB0(v8, *(_DWORD *)(a1 + 248)) != 0 )
      v13 = v13 * flt_591E14;
    *(float *)(a1 + 12) = *(float *)(a1 + 12) + v13;
    if ( *(_DWORD *)(a1 + 684) == 3 )
    {
      *(_DWORD *)(a1 + 20) = 0;
      *(_DWORD *)(a1 + 24) = 0;
      *(_DWORD *)(a1 + 28) = 0;
    }
    else
    {
      if ( *(int *)(a1 + 2042) >> 16 <= 0 || dword_7C4D4C <= *(_DWORD *)(a1 + 488) )
      {
        v14 = sub_41C500();
        if ( v12 == -1 )
          v14 = -v14;
      }
      else
      {
        v14 = *(float *)(a1 + 2036);
      }
      v9 = dword_64F1A4;
      *(float *)(a1 + 20) = *(float *)(dword_64F1A4 + 84 * *(_DWORD *)(a1 + 248) + 24) * v14;
      *(float *)(a1 + 24) = *(float *)(v9 + 84 * *(_DWORD *)(a1 + 248) + 28) * v14;
      *(float *)(a1 + 28) = *(float *)(v9 + 84 * *(_DWORD *)(a1 + 248) + 32) * v14;
    }
    sub_448680();
    *(_DWORD *)(a1 + 460) = 256;
    *(_DWORD *)(a1 + 464) = 256;
    *(_DWORD *)(a1 + 1136) = 256;
    *(_BYTE *)(a1 + 1449) &= ~2u;
    *(_WORD *)(a1 + 2044) = 0;
    return a1;
  }
  return result;
}
