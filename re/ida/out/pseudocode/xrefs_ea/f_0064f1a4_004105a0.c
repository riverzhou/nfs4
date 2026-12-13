int __usercall sub_4105A0@<eax>(int a1@<eax>)
{
  BOOL v1; // eax
  int result; // eax
  float v3; // [esp+4h] [ebp-1Ch]
  float v5; // [esp+10h] [ebp-10h]
  int v6; // [esp+14h] [ebp-Ch]
  float v7; // [esp+18h] [ebp-8h]
  float v8; // [esp+18h] [ebp-8h]
  float v9; // [esp+18h] [ebp-8h]
  float v10; // [esp+18h] [ebp-8h]

  v6 = *(_DWORD *)(a1 + 248);
  if ( dword_7C4CF0 != 0 )
    v1 = dword_65A9D0 - 20 > v6;
  else
    v1 = v6 > 20;
  v5 = *(float *)(a1 + 2072) - *(float *)(a1 + 144);
  v3 = *(float *)(a1 + 2072) + *(float *)(a1 + 144);
  v7 = -((double)*(int *)(dword_64F1A4 + 84 * v6 + 68) * *(float *)(dword_64F1A4 + 84 * v6 + 56));
  if ( (double)(int)(v5 * flt_5917B0) < v7
    || (v8 = (double)*(int *)(dword_64F1A4 + 84 * v6 + 72) * *(float *)(dword_64F1A4 + 84 * v6 + 60),
        (double)(int)(v5 * flt_5917B0) > v8)
    || (v9 = -((double)*(int *)(dword_64F1A4 + 84 * v6 + 68) * *(float *)(dword_64F1A4 + 84 * v6 + 56)),
        (double)(int)(v3 * flt_5917B0) < v9)
    || (v10 = (double)*(int *)(dword_64F1A4 + 84 * v6 + 72) * *(float *)(dword_64F1A4 + 84 * v6 + 60),
        (double)(int)(v3 * flt_5917B0) > v10)
    || v1 )
  {
    result = a1;
    *(_DWORD *)(a1 + 2052) = 0;
  }
  else
  {
    result = a1;
    *(_DWORD *)(a1 + 2052) = 1093664768;
  }
  if ( dword_7C4CF0 != 0 )
  {
    *(_BYTE *)(a1 + 2055) ^= 0x80u;
    return a1;
  }
  return result;
}
