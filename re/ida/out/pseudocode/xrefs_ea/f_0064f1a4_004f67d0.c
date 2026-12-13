double __usercall sub_4F67D0@<st0>(int a1@<eax>)
{
  int v1; // esi
  float v3; // [esp+0h] [ebp-24h]
  float v4; // [esp+4h] [ebp-20h]
  float v5; // [esp+8h] [ebp-1Ch]
  float v6; // [esp+Ch] [ebp-18h]
  float v7; // [esp+14h] [ebp-10h]

  v1 = 84 * *(_DWORD *)(a1 + 248) + dword_64F1A4;
  v6 = *(float *)v1;
  v1 += 4;
  v7 = *(float *)(v1 + 4);
  v5 = *(float *)(a1 + 16) - v7;
  v4 = *(float *)(a1 + 12) - *(float *)v1;
  v3 = *(float *)(a1 + 8) - v6;
  return (float)sub_5470C0(LODWORD(v3), LODWORD(v4), LODWORD(v5), LODWORD(v6), *(_DWORD *)v1, LODWORD(v7), a1);
}
