int __usercall sub_41A290@<eax>(int result@<eax>)
{
  int v1; // esi
  int v2; // edi
  double v3; // st7
  int v4; // esi
  int v5; // edi
  double v6; // st7
  int v7; // ebx
  int v8; // ebx
  int v9; // [esp+4h] [ebp-4h]

  v9 = *(_DWORD *)(result + 248);
  v1 = *(_DWORD *)(result + 1476) - 1;
  if ( v1 == 6 - *(_DWORD *)(dword_64F1A4 + 84 * v9 + 68) || v1 == *(_DWORD *)(dword_64F1A4 + 84 * v9 + 72) + 7 )
  {
    v2 = dword_5CCE98 - 30;
    v3 = *(float *)(dword_64F1A4 + 84 * *(_DWORD *)(result + 248) + 48)
       - (double)*(int *)(dword_64F1A4 + 84 * *(_DWORD *)(result + 248) + 68)
       * *(float *)(dword_64F1A4 + 84 * *(_DWORD *)(result + 248) + 56);
    dword_5CCE98 -= 30;
    if ( v3 < *(float *)(result + 144) )
      dword_5CCE98 = v2 - 50;
  }
  if ( 6 - *(_DWORD *)(dword_64F1A4 + 84 * v9 + 68) == *(_DWORD *)(result + 1476)
    || *(_DWORD *)(dword_64F1A4 + 84 * v9 + 72) + 7 == *(_DWORD *)(result + 1476) )
  {
    if ( (dword_5CCE9C -= 30, *(int *)(result + 1476) < 7)
      && *(float *)(dword_64F1A4 + 84 * *(_DWORD *)(result + 248) + 48)
       - (double)*(int *)(dword_64F1A4 + 84 * *(_DWORD *)(result + 248) + 68)
       * *(float *)(dword_64F1A4 + 84 * *(_DWORD *)(result + 248) + 56) < *(float *)(result + 144)
      || *(int *)(result + 1476) >= 7
      && *(float *)(84 * *(_DWORD *)(result + 248) + dword_64F1A4 + 52)
       - (double)*(int *)(84 * *(_DWORD *)(result + 248) + dword_64F1A4 + 72)
       * *(float *)(84 * *(_DWORD *)(result + 248) + dword_64F1A4 + 60) < *(float *)(result + 144) )
    {
      dword_5CCE9C -= 50;
    }
  }
  v4 = *(_DWORD *)(result + 1476) + 1;
  if ( v4 == 6 - *(_DWORD *)(dword_64F1A4 + 84 * v9 + 68) || v4 == *(_DWORD *)(dword_64F1A4 + 84 * v9 + 72) + 7 )
  {
    v5 = dword_5CCEA0 - 30;
    v6 = *(float *)(dword_64F1A4 + 84 * *(_DWORD *)(result + 248) + 52)
       - (double)*(int *)(dword_64F1A4 + 84 * *(_DWORD *)(result + 248) + 72)
       * *(float *)(dword_64F1A4 + 84 * *(_DWORD *)(result + 248) + 60);
    dword_5CCEA0 -= 30;
    if ( v6 < *(float *)(result + 144) )
      dword_5CCEA0 = v5 - 50;
  }
  v7 = *(_DWORD *)(result + 1476) - 1;
  if ( v7 < 6 - *(_DWORD *)(dword_64F1A4 + 84 * v9 + 68) || v7 > *(_DWORD *)(dword_64F1A4 + 84 * v9 + 72) + 7 )
    dword_5CCE98 -= 200;
  if ( 6 - *(_DWORD *)(dword_64F1A4 + 84 * v9 + 68) > *(_DWORD *)(result + 1476)
    || *(_DWORD *)(dword_64F1A4 + 84 * v9 + 72) + 7 < *(_DWORD *)(result + 1476) )
  {
    dword_5CCE9C -= 200;
  }
  v8 = *(_DWORD *)(result + 1476) + 1;
  if ( v8 < 6 - *(_DWORD *)(dword_64F1A4 + 84 * v9 + 68)
    || (result = *(_DWORD *)(dword_64F1A4 + 84 * v9 + 72) + 7, v8 > result) )
  {
    dword_5CCEA0 -= 200;
  }
  return result;
}
