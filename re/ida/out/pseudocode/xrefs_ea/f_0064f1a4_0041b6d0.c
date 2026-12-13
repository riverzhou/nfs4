double __usercall sub_41B6D0@<st0>(float *a1@<eax>)
{
  float *v1; // edx
  float *v2; // esi
  double v3; // st7
  double result; // st7
  float v5; // [esp+18h] [ebp-30h]
  float v6; // [esp+18h] [ebp-30h]
  float v7; // [esp+1Ch] [ebp-2Ch]
  float v8; // [esp+1Ch] [ebp-2Ch]
  float v9; // [esp+20h] [ebp-28h]
  float v10; // [esp+20h] [ebp-28h]
  float v11; // [esp+24h] [ebp-24h]
  float v12; // [esp+28h] [ebp-20h]
  float v13; // [esp+2Ch] [ebp-1Ch]
  float v14; // [esp+30h] [ebp-18h]
  float v15; // [esp+3Ch] [ebp-Ch]
  int v17; // [esp+44h] [ebp-4h]

  v15 = 0.0;
  v17 = sub_41B2D0((int)a1);
  if ( v17 < 528 && v17 > 516 && dword_7C4CE4 == 10 && a1[522] < 0.0 )
    v15 = -10.0;
  v2 = (float *)(84 * v17 + dword_64F1A4);
  v14 = *v2++;
  v3 = a1[522] + v15;
  v9 = a1[43] * v3;
  v7 = a1[42] * v3;
  v5 = a1[41] * v3;
  v10 = v2[1] + v9;
  v8 = *v2 + v7;
  v6 = v14 + v5;
  v13 = v10 - a1[4];
  v12 = v8 - a1[3];
  v11 = v6 - a1[2];
  *v1 = v11;
  v1[1] = v12;
  v1[2] = v13;
  __asm { ffree   st }
  return result;
}
