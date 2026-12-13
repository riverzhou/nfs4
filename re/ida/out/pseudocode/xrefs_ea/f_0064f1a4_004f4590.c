int __usercall sub_4F4590@<eax>(float *a1@<eax>, int a2@<edx>, int a3@<ecx>, float *a4@<ebx>)
{
  int v4; // edx
  int v5; // ecx
  int v6; // ecx
  double v7; // st7
  int v8; // eax
  int result; // eax
  _BYTE v10[12]; // [esp+0h] [ebp-40h] BYREF
  float v11; // [esp+24h] [ebp-1Ch]
  float v12; // [esp+28h] [ebp-18h]
  float v13; // [esp+2Ch] [ebp-14h]
  float *v14; // [esp+30h] [ebp-10h]
  float *v15; // [esp+34h] [ebp-Ch]
  int v16; // [esp+38h] [ebp-8h]
  int v17; // [esp+3Ch] [ebp-4h]

  v15 = a1;
  v16 = a2;
  v14 = a4;
  v17 = a3;
  sub_439350(a2, (int)(a1 + 62));
  *((_DWORD *)v15 + 61) = v16;
  v4 = dword_64F1A4;
  v15[41] = *(float *)(dword_64F1A4 + 84 * v16 + 36);
  v15[42] = *(float *)(v4 + 84 * v16 + 40);
  v15[43] = *(float *)(v4 + 84 * v16 + 44);
  v15[44] = *(float *)(v4 + 84 * v16 + 12);
  v15[45] = *(float *)(v4 + 84 * v16 + 16);
  v15[46] = *(float *)(v4 + 84 * v16 + 20);
  v15[47] = *(float *)(v4 + 84 * v16 + 24);
  v15[48] = *(float *)(v4 + 84 * v16 + 28);
  v15[49] = *(float *)(v4 + 84 * v16 + 32);
  sub_4E9C80(v15 + 41);
  sub_4E9C80(v15 + 44);
  sub_4E9C80(v15 + 47);
  sub_546FE0(v5, v10);
  v15[104] = *v14;
  v11 = sub_5470C0();
  v12 = sub_5470C0();
  v13 = sub_5470C0();
  v6 = dword_64F1A4;
  v15[2] = *(float *)(dword_64F1A4 + 84 * v16) + v11;
  v15[3] = *(float *)(v6 + 84 * v16 + 4) + v12;
  v15[4] = *(float *)(v6 + 84 * v16 + 8) + v13;
  v15[57] = v15[2];
  v15[58] = v15[3];
  v15[59] = v15[4];
  sub_4F4310((int)v15);
  sub_4F3D60((int)v15);
  sub_4F43F0(v15, v17);
  sub_4F44C0(v15, v17);
  v15[31] = 0.0;
  v15[32] = 1.0;
  v15[33] = 0.0;
  v15[54] = *(float *)(dword_64F1A4 + 84 * v16 + 4);
  v7 = sub_4F3FC0((int)v15);
  v15[55] = v7;
  v15[3] = v15[3] - v15[55];
  v15[55] = 0.0;
  if ( *((_DWORD *)v15 + 78) != 0 )
    v8 = *(unsigned __int8 *)(*((_DWORD *)v15 + 79) + 8);
  else
    v8 = 1;
  *((_DWORD *)v15 + 117) = v8;
  result = (_DWORD)v15[117] & 0x1F;
  *((_DWORD *)v15 + 118) = result;
  return result;
}
