BOOL __usercall sub_4399D0@<eax>(float *a1@<eax>, int a2@<edx>)
{
  int v2; // esi
  int v3; // edx
  float v5; // [esp+Ch] [ebp-24h]
  float v6; // [esp+10h] [ebp-20h]
  float v7; // [esp+14h] [ebp-1Ch]
  float v8; // [esp+18h] [ebp-18h]
  float v9; // [esp+20h] [ebp-10h]
  float v11; // [esp+2Ch] [ebp-4h]

  v2 = dword_64F1A4 + 84 * a2;
  v8 = *(float *)v2;
  v2 += 4;
  v9 = *(float *)(v2 + 4);
  v7 = a1[2] - v9;
  v6 = a1[1] - *(float *)v2;
  v5 = *a1 - v8;
  v11 = sub_5470C0(
          *(_DWORD *)(dword_64F1A4 + 84 * a2 + 36),
          *(_DWORD *)(dword_64F1A4 + 84 * a2 + 40),
          *(_DWORD *)(dword_64F1A4 + 84 * a2 + 44),
          LODWORD(v5),
          LODWORD(v6),
          LODWORD(v7),
          LODWORD(v8),
          *(_DWORD *)v2,
          LODWORD(v9));
  v3 = 84 * a2;
  if ( v11 <= 0.0 )
    return *(_BYTE *)(v3 + dword_64F1A4 + 80) == 2;
  else
    return *(_BYTE *)(v3 + dword_64F1A4 + 81) == 2;
}
