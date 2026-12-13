int __usercall sub_4EEE40@<eax>(_DWORD *a1@<eax>)
{
  int result; // eax
  int v2; // [esp+0h] [ebp-20h]
  int v3; // [esp+4h] [ebp-1Ch]
  int i; // [esp+8h] [ebp-18h]
  _DWORD *v5; // [esp+Ch] [ebp-14h]
  int v6; // [esp+10h] [ebp-10h]
  int k; // [esp+18h] [ebp-8h]
  int j; // [esp+1Ch] [ebp-4h]

  v5 = a1 + 2062;
  for ( i = 0; ; ++i )
  {
    result = i;
    if ( i >= a1[71] )
      break;
    v3 = (int)&v5[8 * a1[i + 264]] + a1[8];
    v2 = (int)&v5[14 * a1[i + 392]] + a1[7];
    v6 = 132 * a1[i + 392] + a1[1];
    for ( j = 0; j < a1[i + 328]; ++j )
      *(_DWORD *)(v3 + 32 * j + 20) = 0;
    for ( k = 0; k < a1[i + 456]; ++k )
    {
      *(_DWORD *)(v6 + 8) = 32 * *(_DWORD *)(v2 + 4) + v3;
      *(_DWORD *)(v6 + 12) = 32 * *(_DWORD *)(v2 + 8) + v3;
      *(_DWORD *)(v6 + 16) = 32 * *(_DWORD *)(v2 + 12) + v3;
      *(_WORD *)(v6 + 4) = 3;
      *(float *)(v6 + 32) = *(float *)(v2 + 32);
      *(float *)(v6 + 36) = *(float *)(v2 + 44);
      *(float *)(v6 + 40) = *(float *)(v2 + 36);
      *(float *)(v6 + 44) = *(float *)(v2 + 48);
      *(float *)(v6 + 48) = *(float *)(v2 + 40);
      *(float *)(v6 + 52) = *(float *)(v2 + 52);
      *(_WORD *)(v6 + 6) = *(_WORD *)v2;
      if ( (*(_BYTE *)(v2 + 28) & 4) != 0 )
        *(_BYTE *)(v6 + 7) |= 1u;
      if ( (*(_BYTE *)(v2 + 28) & 8) != 0 )
        *(_BYTE *)(v6 + 7) |= 2u;
      if ( (*(_BYTE *)(v2 + 28) & 1) != 0 )
        *(_BYTE *)(v6 + 7) |= 4u;
      if ( (*(_BYTE *)(v2 + 28) & 2) != 0 )
        *(_BYTE *)(v6 + 7) |= 8u;
      v6 += 132;
      v2 += 56;
    }
  }
  return result;
}
