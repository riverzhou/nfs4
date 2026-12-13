float *__usercall sub_4F63D0@<eax>(float *result@<eax>, int a2@<ecx>)
{
  float *v2; // esi
  double v3; // st7
  float v4; // [esp+0h] [ebp-34h]
  float v5; // [esp+4h] [ebp-30h]
  float v6; // [esp+8h] [ebp-2Ch]
  float v7[6]; // [esp+Ch] [ebp-28h] BYREF
  float v8; // [esp+24h] [ebp-10h]
  float v9; // [esp+28h] [ebp-Ch]
  float v10; // [esp+2Ch] [ebp-8h]
  float *v11; // [esp+30h] [ebp-4h]

  v11 = result;
  if ( *((_BYTE *)result + 4) != 0 )
  {
    v7[0] = v11[44];
    v7[1] = v11[45];
    v7[2] = v11[46];
    sub_4F4C00((int)v11, v7, a2, *((_DWORD *)v11 + 32));
    sub_4F4D90(v11);
    v2 = (float *)(dword_64F1A4 + 84 * *((_DWORD *)v11 + 62));
    v8 = *v2++;
    v9 = *v2;
    v10 = v2[1];
    v6 = v11[4] - v10;
    v5 = v11[3] - v9;
    v4 = v11[2] - v8;
    v7[3] = *(float *)(dword_64F1A4 + 84 * *((_DWORD *)v11 + 62) + 36);
    v7[4] = *(float *)(dword_64F1A4 + 84 * *((_DWORD *)v11 + 62) + 36);
    v7[5] = *(float *)(dword_64F1A4 + 84 * *((_DWORD *)v11 + 62) + 36);
    v3 = sub_5470C0(LODWORD(v4), LODWORD(v5), LODWORD(v6));
    result = v11;
    v11[104] = v3;
  }
  return result;
}
