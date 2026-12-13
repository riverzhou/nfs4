int __usercall sub_401DC0@<eax>(_DWORD *a1@<eax>)
{
  _DWORD *v1; // esi
  int v2; // ecx
  int v3; // ebx
  int v4; // ecx
  int result; // eax
  int v6; // [esp+40h] [ebp+36h]
  int v7; // [esp+44h] [ebp+3Ah]
  int v8; // [esp+4Ch] [ebp+42h]
  _DWORD v9[3]; // [esp+50h] [ebp+46h] BYREF
  _DWORD v10[9]; // [esp+5Ch] [ebp+52h] BYREF
  _DWORD *v11; // [esp+80h] [ebp+76h]
  int v12; // [esp+84h] [ebp+7Ah]
  int v13; // [esp+88h] [ebp+7Eh]

  v11 = a1;
  v12 = 0;
  v13 = a1[62];
  qmemcpy(a1 + 591, unk_5C3A3C, 36);
  v10[6] = *(_DWORD *)(dword_64F1A4 + 84 * v13 + 36);
  v10[7] = *(_DWORD *)(dword_64F1A4 + 84 * v13 + 40);
  v10[8] = *(_DWORD *)(dword_64F1A4 + 84 * v13 + 44);
  v10[3] = *(_DWORD *)(dword_64F1A4 + 84 * v13 + 24);
  v10[4] = *(_DWORD *)(dword_64F1A4 + 84 * v13 + 28);
  v10[5] = *(_DWORD *)(dword_64F1A4 + 84 * v13 + 32);
  v1 = (_DWORD *)(dword_64F1A4 + 84 * v13);
  v10[0] = *v1++;
  v10[1] = *v1;
  v10[2] = v1[1];
  sub_546ED0(v9, v10);
  if ( sub_5470C0() > 0.0 )
  {
    v2 = v12;
    LOBYTE(v2) = v12 ^ 1;
    v12 = v2;
  }
  if ( sub_5470C0() < 0.0 )
  {
    v3 = v12;
    LOBYTE(v3) = v12 ^ 1;
    v12 = v3;
  }
  sub_401CD0((int)v11, v12);
  sub_439830();
  if ( v8 != 0 || v6 == 0 || (*(_BYTE *)(v7 + 8) & 0x1F) == 0 || (*(_BYTE *)(v7 + 8) & 0x1F) == 0xE )
  {
    v4 = v12;
    LOBYTE(v4) = v12 ^ 1;
    v12 = v4;
    sub_401CD0((int)v11, v4);
    sub_439830();
  }
  v11[588] = 1;
  v11[589] = 1;
  result = v12;
  v11[590] = v12;
  return result;
}
