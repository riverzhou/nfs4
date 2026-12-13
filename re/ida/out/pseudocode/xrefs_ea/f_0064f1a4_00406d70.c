void __usercall sub_406D70(int a1@<eax>)
{
  int v1; // eax
  double v2; // [esp+8h] [ebp-20h]
  float v3; // [esp+10h] [ebp-18h]
  int v4; // [esp+14h] [ebp-14h]
  float v5; // [esp+18h] [ebp-10h]
  float v7; // [esp+24h] [ebp-4h]

  v3 = fabs(*(float *)(a1 + 412));
  if ( *(_DWORD *)(a1 + 324) != 0 || v3 >= dbl_5911A7 )
  {
    v4 = (int)(v3 * dbl_5911AF * dbl_5911B7);
    if ( v4 < 0 )
    {
      if ( v4 + *(_DWORD *)(a1 + 248) >= 0 )
        v1 = v4 + *(_DWORD *)(a1 + 248);
      else
        v1 = dword_65A9D0 + v4 + *(_DWORD *)(a1 + 248);
    }
    else if ( v4 + *(_DWORD *)(a1 + 248) < dword_65A9D0 )
    {
      v1 = v4 + *(_DWORD *)(a1 + 248);
    }
    else
    {
      v1 = v4 + *(_DWORD *)(a1 + 248) - dword_65A9D0;
    }
    v5 = *(float *)(dword_64F1A4 + 84 * v1) - *(float *)(a1 + 8);
    v7 = *(float *)(dword_64F1A4 + 84 * v1 + 8) - *(float *)(a1 + 16);
    sub_547250(v5, v7);
    *(float *)(a1 + 676) = v5;
    v2 = *(float *)(a1 + 676);
    if ( v2 < 0.0 )
      *(float *)(a1 + 676) = v2 + 1.0;
  }
  else
  {
    sub_406D20(a1);
  }
}
