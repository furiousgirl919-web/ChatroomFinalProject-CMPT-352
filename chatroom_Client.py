import socket
HOST = "127.0.0.1" #make host something user enters personally??
#my personal IP address is 146.86.116.89
PORT = 3500

client_socket = socket.socket(
    socket.AF_INET,
    socket.SOCK_STREAM
)

client_socket.connect((HOST, PORT))

class chatroom_Client ():
    pass


if __name__ == "__main__":
    print("Please enter your username to enter chatroom!")