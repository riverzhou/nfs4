int __usercall sub_526B10@<eax>(int a1@<eax>, int a2@<edx>, int a3@<ecx>, int a4@<ebx>)
{
  float *v4; // edi
  float *v5; // edi
  _DWORD *v6; // esi
  _DWORD *v7; // edi
  double v8; // st7
  _DWORD *v9; // esi
  _DWORD *v10; // edi
  double v11; // st7
  double v12; // st6
  int v13; // ecx
  _DWORD v15[3]; // [esp+0h] [ebp-44h] BYREF
  float v16[3]; // [esp+Ch] [ebp-38h] BYREF
  float v17[3]; // [esp+18h] [ebp-2Ch] BYREF
  float v18[3]; // [esp+24h] [ebp-20h] BYREF
  int v19; // [esp+30h] [ebp-14h]
  int v20; // [esp+34h] [ebp-10h]
  int v21; // [esp+38h] [ebp-Ch]
  int v22; // [esp+3Ch] [ebp-8h]
  float v23; // [esp+40h] [ebp-4h]

  v21 = a1;
  v20 = a2;
  v19 = a4;
  v22 = a3;
  v15[0] = unk_5BF2F4;
  v15[1] = unk_5BF2F8;
  v15[2] = unk_5BF2FC;
  v23 = ((double)*(int *)(dword_64F1A4 + 84 * v20 + 68) * *(float *)(dword_64F1A4 + 84 * v20 + 56)
       + (double)*(int *)(dword_64F1A4 + 84 * v20 + 72) * *(float *)(dword_64F1A4 + 84 * v20 + 60))
      * flt_59EEB9;
  sub_5268B0(a2, a4, 0, v16);
  v4 = (float *)((char *)&unk_87F38C + 80 * v21);
  *v4++ = v16[0];
  *v4 = v16[1];
  v4[1] = v16[2];
  sub_5268B0(v20, v19, 1, v18);
  v5 = (float *)((char *)&unk_87F380 + 80 * v21);
  *v5++ = v18[0];
  *v5 = v18[1];
  v5[1] = v18[2];
  v6 = (_DWORD *)((char *)&unk_87F38C + 80 * v21);
  v7 = (_DWORD *)((char *)&unk_87F368 + 80 * v21);
  *v7 = *v6++;
  *++v7 = *v6;
  v7[1] = v6[1];
  v8 = flt_59EEBD;
  flt_87F36C[20 * v21] = flt_87F36C[20 * v21] + flt_59EEBD;
  v9 = (_DWORD *)((char *)&unk_87F380 + 80 * v21);
  v10 = (_DWORD *)((char *)&unk_87F374 + 80 * v21);
  *v10 = *v9++;
  *++v10 = *v9;
  v10[1] = v9[1];
  flt_87F378[20 * v21] = v8 + flt_87F378[20 * v21];
  dword_87F364[20 * v21] = 1;
  flt_87F3AC[20 * v21] = v23 * dbl_59EEC5;
  dword_87F398[20 * v21] = v20;
  dword_87F39C[20 * v21] = v19;
  dword_87F3B0[20 * v21] = v22;
  v11 = *(float *)&dword_87F364[20 * v21 + 4] - *(float *)&dword_87F364[20 * v21 + 1];
  v12 = *(float *)&dword_87F364[20 * v21 + 5] - *(float *)&dword_87F364[20 * v21 + 2];
  v17[2] = *(float *)&dword_87F364[20 * v21 + 6] - *(float *)&dword_87F364[20 * v21 + 3];
  v17[1] = v12;
  v17[0] = v11;
  sub_4E9C80(v17);
  return sub_547030(v13, v15);
}
