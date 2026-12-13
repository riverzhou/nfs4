int __usercall sub_41E4E0@<eax>(int a1@<eax>, int a2@<edx>)
{
  _BYTE v3[12]; // [esp+1Ch] [ebp-18h] BYREF
  int v4; // [esp+28h] [ebp-Ch]
  int v5; // [esp+2Ch] [ebp-8h]
  float v6; // [esp+30h] [ebp-4h]

  v4 = a1;
  v5 = a2;
  sub_546ED0(v3, a1);
  v6 = sub_5470C0();
  return sub_41CCE0(v5, v6);
}
