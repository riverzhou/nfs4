int __userpurge sub_41CCE0@<eax>(int a1@<eax>, float a2)
{
  double v2; // st7
  int result; // eax
  float v4; // [esp+8h] [ebp-10h]
  float v5; // [esp+10h] [ebp-8h]
  int v6; // [esp+14h] [ebp-4h]
  int v7; // [esp+14h] [ebp-4h]
  float v8; // [esp+24h] [ebp+Ch]

  if ( a2 >= 0.0 )
  {
    v6 = 7;
    v4 = *(float *)(dword_64F1A4 + 84 * a1 + 60);
    v2 = a2 - v4 * flt_591FA0;
  }
  else
  {
    v6 = 6;
    v4 = *(float *)(dword_64F1A4 + 84 * a1 + 56);
    v2 = v4 * flt_591FA0 + a2;
  }
  v8 = v2;
  v5 = v8 * dword_5CCF50[(int)(v4 * flt_591FA4)];
  v7 = (int)v5 + v6;
  if ( v7 >= 0 )
    result = v7;
  else
    result = 0;
  if ( result > 13 )
    return 13;
  return result;
}
