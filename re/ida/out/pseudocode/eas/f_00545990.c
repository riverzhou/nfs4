_DWORD *__usercall sub_545990@<eax>(char *a1@<eax>, int a2@<edx>, int a3@<ebx>)
{
  int v3; // edi
  _DWORD *v4; // ebp
  unsigned int v5; // eax
  int v6; // ecx
  int v7; // ecx
  int v8; // ebx
  int v9; // eax
  int v10; // ecx
  _DWORD *v11; // esi
  int v12; // ecx
  int v13; // eax
  unsigned int v14; // ebp
  unsigned int v16; // ebp
  int v18; // [esp+4h] [ebp-18h]
  int v21; // [esp+Ch] [ebp-10h]

  v3 = dword_9E6C4C[a3 & 0xF];
  v4 = nullptr;
  if ( *(_DWORD *)(v3 + 56) != 0 )
    EnterCriticalSection(*(LPCRITICAL_SECTION *)(v3 + 56));
  if ( a2 < 0 )
  {
    if ( *(_DWORD *)(v3 + 56) != 0 )
      LeaveCriticalSection(*(LPCRITICAL_SECTION *)(v3 + 56));
    return nullptr;
  }
  else
  {
    v5 = sub_545600(a1, a3);
    v18 = *(_DWORD *)(v3 + 40) - 1;
    v7 = (~v18 & (v18 + v6 + v5 + 16)) - 16;
    v8 = a3 & 0x10;
    if ( (a3 & 0x20) != 0 )
      v9 = sub_545470(v3, v7, v8);
    else
      v9 = sub_545440(v3, v7, v8);
    v11 = (_DWORD *)v9;
    if ( v9 != 0 )
    {
      sub_545520(v10, v9);
      v13 = v11[1] - v12;
      if ( v13 > 64 )
      {
        if ( (a3 & 0x10) != 0 )
        {
          v14 = (unsigned int)v11;
          v11 = (_DWORD *)((char *)v11 + (~v18 & v13));
          *(_DWORD *)(*(_DWORD *)(v14 + 8) + 12) = v11;
          v11[2] = *(_DWORD *)(v14 + 8);
          v11[3] = v14;
          sub_545560(v14, nullptr, 0, 0, 0, *(_DWORD *)(v14 + 12), (int)v11);
          sub_5454C0(v3, v14);
        }
        else
        {
          v16 = (unsigned int)v11 + v12 + 16;
          *(_DWORD *)(v11[2] + 12) = v16;
          sub_545560(v16, nullptr, 0, 0, 0, (int)v11, v11[2]);
          sub_5454C0(v3, v16);
          v11[2] = v16;
        }
      }
      v21 = *(_DWORD *)(v3 + 52) & 0x700 | a3;
      if ( a1 == nullptr )
        BYTE1(v21) &= ~1u;
      v4 = v11 + 4;
      sub_545560((int)v11, a1, *(_DWORD *)(v3 + 48), a2, v21, v11[3], v11[2]);
    }
    if ( *(_DWORD *)(v3 + 56) != 0 )
      LeaveCriticalSection(*(LPCRITICAL_SECTION *)(v3 + 56));
    return v4;
  }
}
