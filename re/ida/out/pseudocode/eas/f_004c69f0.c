int __usercall sub_4C69F0@<eax>(int a1@<eax>, int a2@<edx>)
{
  int v3; // edx
  int *v6; // [esp+8h] [ebp-10h]
  int *v7; // [esp+Ch] [ebp-Ch]
  int v8; // [esp+10h] [ebp-8h]

  v8 = (dword_853B5C - (__CFSHL__(dword_853B5C >> 31, 3) + 8 * (dword_853B5C >> 31))) >> 3;
  if ( dword_7C3C00 != 1 )
    return 0;
  v6 = (int *)sub_4C65E0(v8);
  v7 = (int *)sub_4C65E0(v3 + v8);
  sub_4C6540(v6, v7, a1, (dword_853B5C & 7) << 13, a2);
  return 1;
}
