double __usercall sub_41E2A0@<st0>(int a1@<eax>, float *a2@<esi>)
{
  double result; // st7
  float v3; // [esp+0h] [ebp-50h]
  float v4; // [esp+4h] [ebp-4Ch]
  float v5; // [esp+8h] [ebp-48h]
  float v6; // [esp+18h] [ebp-38h]
  float v7; // [esp+1Ch] [ebp-34h]
  float v8; // [esp+20h] [ebp-30h]
  float v9; // [esp+24h] [ebp-2Ch]
  float v10; // [esp+28h] [ebp-28h]
  float v11; // [esp+2Ch] [ebp-24h]
  float v12; // [esp+30h] [ebp-20h]
  float v13; // [esp+34h] [ebp-1Ch]
  float v14; // [esp+38h] [ebp-18h]
  float v15; // [esp+48h] [ebp-8h]

  v3 = *(float *)(dword_64F1A4 + 84 * a1);
  v4 = *(float *)(dword_64F1A4 + 84 * a1 + 4);
  v5 = *(float *)(dword_64F1A4 + 84 * a1 + 8);
  v6 = *(float *)(dword_64F1A4 + 84 * a1 + 36);
  v7 = *(float *)(dword_64F1A4 + 84 * a1 + 40);
  v8 = *(float *)(dword_64F1A4 + 84 * a1 + 44);
  v15 = sub_41C590(a1);
  v14 = v8 * v15;
  v13 = v7 * v15;
  v12 = v6 * v15;
  v11 = v5 + v14;
  v10 = v4 + v13;
  v9 = v3 + v12;
  *a2 = v9;
  a2[1] = v10;
  a2[2] = v11;
  __asm { ffree   st }
  return result;
}
