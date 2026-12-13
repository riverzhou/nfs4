int __usercall sub_43B940@<eax>(int a1@<eax>, int a2@<edx>)
{
  char v2; // al
  _DWORD *v3; // esi
  float v4; // eax
  float v7; // [esp+6Ch] [ebp-Ch]

  if ( *(_DWORD *)(a1 + 184) != 0 )
    v2 = *(_BYTE *)(*(_DWORD *)(a1 + 188) + 8);
  else
    v2 = 1;
  if ( *(_DWORD *)(a1 + 184) != 0 && (v2 & 0x1F) != 0 && (v2 & 0x1F) != 0xE )
  {
    v3 = *(_DWORD **)(a1 + 140);
    sub_4E9B50(
      *v3,
      v3[1],
      v3[2],
      **(_DWORD **)(a1 + 144),
      *(_DWORD *)(*(_DWORD *)(a1 + 144) + 4),
      *(_DWORD *)(*(_DWORD *)(a1 + 144) + 8),
      **(_DWORD **)(a1 + 148),
      *(_DWORD *)(*(_DWORD *)(a1 + 148) + 4),
      *(_DWORD *)(*(_DWORD *)(a1 + 148) + 8),
      **(_DWORD **)(a1 + 152),
      *(_DWORD *)(*(_DWORD *)(a1 + 152) + 4),
      *(_DWORD *)(*(_DWORD *)(a1 + 152) + 8));
  }
  v7 = sub_4E9A50() + dbl_592A35;
  if ( *(float *)(a2 + 4) <= (double)v7 )
    v4 = v7;
  else
    v4 = *(float *)(a2 + 4);
  *(float *)(a2 + 4) = v4;
  return a2;
}
