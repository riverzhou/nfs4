int __usercall sub_43B820@<eax>(int a1@<eax>, float *a2@<edx>)
{
  double v2; // st7
  double v3; // st6
  double v4; // st7
  double v5; // st6
  float *v6; // ecx
  double v7; // st7
  double v8; // st6
  float v10; // [esp+0h] [ebp-3Ch]
  float v11; // [esp+4h] [ebp-38h]
  float v12; // [esp+8h] [ebp-34h]
  float v13; // [esp+18h] [ebp-24h] BYREF
  float v14; // [esp+1Ch] [ebp-20h]
  float v15; // [esp+20h] [ebp-1Ch]
  float v16; // [esp+24h] [ebp-18h]
  float v17; // [esp+28h] [ebp-14h]
  float v18; // [esp+2Ch] [ebp-10h]
  float v19; // [esp+30h] [ebp-Ch]
  float *v20; // [esp+34h] [ebp-8h]
  _DWORD *v21; // [esp+38h] [ebp-4h]

  v21 = (_DWORD *)a1;
  v20 = a2;
  v19 = *(float *)(a1 + 212);
  v10 = *(float *)(dword_64F1A4 + 84 * *(_DWORD *)(a1 + 120) + 36) * v19;
  v11 = *(float *)(dword_64F1A4 + 84 * *(_DWORD *)(a1 + 120) + 40) * v19;
  v12 = *(float *)(dword_64F1A4 + 84 * *(_DWORD *)(a1 + 120) + 44) * v19;
  v2 = *a2 + v10;
  v3 = a2[1] + v11;
  v18 = a2[2] + v12;
  v17 = v3;
  v16 = v2;
  v4 = *a2 - v10;
  v5 = a2[1] - v11;
  v15 = a2[2] - v12;
  v14 = v5;
  v13 = v4;
  sub_43AEA0(a1, (int)&v13);
  sub_43B500(v21, &v13, v16, v17, v18);
  v6 = v20;
  v7 = v13 + v10;
  v8 = v14 + v11;
  v20[2] = v15 + v12;
  v6[1] = v8;
  *v6 = v7;
  return sub_43AEA0((int)v21, (int)v20);
}
