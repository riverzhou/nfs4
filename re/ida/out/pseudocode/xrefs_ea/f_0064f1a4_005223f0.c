int sub_5223F0()
{
  int result; // eax
  float v1[2]; // [esp+0h] [ebp-1Ch] BYREF
  float v2; // [esp+8h] [ebp-14h]
  int v3; // [esp+Ch] [ebp-10h]
  float *v4; // [esp+10h] [ebp-Ch]
  int i; // [esp+14h] [ebp-8h]
  int v6; // [esp+18h] [ebp-4h]

  for ( i = 0; ; ++i )
  {
    result = i;
    if ( i >= dword_86FA88 )
      break;
    v4 = (float *)dword_86FA60[i];
    sub_4F48D0((int)v4);
    v3 = dword_65A9D0 - 10;
    v1[0] = 0.0;
    v1[1] = 0.0;
    v2 = 0.0;
    v1[0] = (double)*(int *)(dword_64F1A4 + 84 * (dword_65A9D0 - 10) + 72)
          * *(float *)(dword_64F1A4 + 84 * (dword_65A9D0 - 10) + 60)
          + dbl_59ED3E;
    v6 = i;
    v2 = dbl_59ED3E * (double)i;
    sub_4F4590(v4, dword_65A9D0 - 10, dword_7C4CF0, v1);
    v4[60] = v4[62];
    *((_BYTE *)v4 + 4) = 0;
  }
  return result;
}
