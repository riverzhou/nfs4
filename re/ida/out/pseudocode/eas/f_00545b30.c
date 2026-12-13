int __usercall sub_545B30@<eax>(int a1@<eax>)
{
  int v2; // ebx
  unsigned int v3; // ecx
  int v4; // edi
  int v5; // esi
  int v6; // esi

  if ( a1 == 0 )
    return 1;
  v2 = dword_9E6C4C[*(_WORD *)(a1 - 14) & 0xF];
  if ( *(_DWORD *)(v2 + 56) != 0 )
    EnterCriticalSection(*(LPCRITICAL_SECTION *)(v2 + 56));
  v3 = a1 - 16;
  v4 = *(_DWORD *)(a1 - 16 + 12);
  v5 = *(_DWORD *)(a1 - 16 + 8);
  if ( (*(_BYTE *)(v4 + 3) & 0x40) != 0 )
  {
    sub_545520(v4, v4);
    v4 = *(_DWORD *)(v4 + 12);
    *(_DWORD *)(v3 + 8) = v5;
    *(_DWORD *)(v4 + 8) = v3;
    *(_DWORD *)(v5 + 12) = v3;
  }
  if ( (*(_BYTE *)(v5 + 3) & 0x40) != 0 )
  {
    sub_545520(v3, v5);
    v6 = *(_DWORD *)(v5 + 8);
    *(_DWORD *)(v3 + 12) = v4;
    *(_DWORD *)(v3 + 8) = v6;
    *(_DWORD *)(v6 + 12) = v3;
  }
  sub_5454C0(v2, v3);
  if ( *(_DWORD *)(v2 + 56) == 0 )
    return 1;
  LeaveCriticalSection(*(LPCRITICAL_SECTION *)(v2 + 56));
  return 1;
}
