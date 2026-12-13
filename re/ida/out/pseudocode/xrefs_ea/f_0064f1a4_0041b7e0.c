double __usercall sub_41B7E0@<st0>(int a1@<eax>, float *a2@<esi>)
{
  float *v3; // esi
  double v4; // st7
  double result; // st7
  float v6; // [esp+0h] [ebp-40h]
  float v7; // [esp+4h] [ebp-3Ch]
  float v8; // [esp+8h] [ebp-38h]
  float v9; // [esp+18h] [ebp-28h]
  float v10; // [esp+18h] [ebp-28h]
  float v11; // [esp+1Ch] [ebp-24h]
  float v12; // [esp+1Ch] [ebp-24h]
  float v13; // [esp+20h] [ebp-20h]
  float v14; // [esp+20h] [ebp-20h]
  float v15; // [esp+30h] [ebp-10h]

  v3 = (float *)(84 * *(_DWORD *)(a1 + 1516) + dword_64F1A4);
  v15 = *v3++;
  v4 = *(float *)(a1 + 2088);
  v13 = *(float *)(a1 + 172) * v4;
  v11 = *(float *)(a1 + 168) * v4;
  v9 = *(float *)(a1 + 164) * v4;
  v14 = v3[1] + v13;
  v12 = *v3 + v11;
  v10 = v15 + v9;
  v8 = v14 - *(float *)(a1 + 16);
  v7 = v12 - *(float *)(a1 + 12);
  v6 = v10 - *(float *)(a1 + 8);
  *a2 = v6;
  a2[1] = v7;
  a2[2] = v8;
  __asm { ffree   st }
  return result;
}
